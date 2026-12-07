//! N-7: thuat ngu theo du an va theo cuoc hop (spec-n7-thuat-ngu.md).
mod common;
use common::*;
use rlt_features::glossary::*;
use rlt_features::FeatureError;
use rlt_store::*;
use serde_json::Value;
use std::time::Instant;

fn en_pt(src: &str, dst: &str) -> NewTerm {
    NewTerm::translated(src, dst, "en", "pt-PT")
}

fn req(project: Option<i64>, meeting: Meeting) -> Request {
    Request {
        target_lang: "pt-PT".into(),
        listen_langs: vec!["en".into()],
        project_id: project,
        meeting,
        for_soniox: true,
    }
}

fn src_list(ctx: &SonioxContext) -> Vec<String> {
    let v = ctx.context.as_ref().unwrap();
    v["terms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap().to_string())
        .collect()
}

fn pairs(ctx: &SonioxContext) -> Vec<(String, String)> {
    let v = ctx.context.as_ref().unwrap();
    v["translation_terms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["source"].as_str().unwrap().to_string(),
                p["target"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn session(s: &Store, id: &str, project: Option<i64>) {
    let mut ns = NewSession::new(id, "Reunião", "2026-12-01T10:00:00.000Z", "pt-PT");
    ns.listen_langs = r#"["en"]"#.into();
    s.create_session(&ns).unwrap();
    s.finish_session(id, "stopped", "2026-12-01T11:00:00.000Z", 3_600_000)
        .unwrap();
    if project.is_some() {
        set_session_project(s, id, project).unwrap();
    }
}

#[test]
fn ba_pham_vi_tach_biet_va_ham_cu_chi_thay_chung() {
    let s = new_store();
    let p = create_project(&s, "Alfa", None).unwrap();
    add_term(&s, &en_pt("Global", "Geral")).unwrap();
    add_term_in(&s, &Scope::Project(p), &en_pt("Proj", "Projeto")).unwrap();
    add_term_in(&s, &Scope::Meeting(None), &en_pt("Draft", "Rascunho")).unwrap();
    assert_eq!(count_terms(&s).unwrap(), 1);
    assert_eq!(count_terms_in(&s, &Scope::Project(p)).unwrap(), 1);
    assert_eq!(count_terms_in(&s, &Scope::Meeting(None)).unwrap(), 1);
    assert_eq!(list_terms(&s).unwrap()[0].term_source, "Global");
    // Cung chu o hai pham vi khac nhau khong phai muc trung
    add_term_in(&s, &Scope::Project(p), &en_pt("Global", "Outro")).unwrap();
    // nhung trung trong cung pham vi thi bi tu choi
    assert!(matches!(
        add_term_in(&s, &Scope::Project(p), &en_pt("global", "X")),
        Err(FeatureError::Duplicate(_))
    ));
}

#[test]
fn ac_n7_4_1_35_muc_dung_thu_tu_va_cung_so_phan_tu() {
    let s = new_store();
    let p = create_project(&s, "Alfa", None).unwrap();
    for i in 0..10 {
        add_term(&s, &en_pt(&format!("g{i:02}"), &format!("G{i:02}"))).unwrap();
    }
    for i in 0..20 {
        add_term_in(
            &s,
            &Scope::Project(p),
            &en_pt(&format!("p{i:02}"), &format!("P{i:02}")),
        )
        .unwrap();
    }
    for i in 0..5 {
        add_term_in(
            &s,
            &Scope::Meeting(None),
            &en_pt(&format!("m{i:02}"), &format!("M{i:02}")),
        )
        .unwrap();
    }
    let ctx = build_context(&s, &req(Some(p), Meeting::Draft)).unwrap();
    assert_eq!((ctx.sent, ctx.skipped, ctx.total), (35, 0, 35));
    assert_eq!(
        ctx.by_scope,
        ScopeCounts {
            global: 10,
            project: 20,
            meeting: 5
        }
    );
    let terms = src_list(&ctx);
    assert_eq!(terms.len(), 35);
    assert_eq!(pairs(&ctx).len(), 35);
    // cung thu tu giua terms va translation_terms
    assert_eq!(
        terms,
        pairs(&ctx).into_iter().map(|p| p.0).collect::<Vec<_>>()
    );
    // thu tu uu tien: cuoc hop, du an, Chung (khong ghim, chua dung)
    assert!(terms[..5].iter().all(|t| t.starts_with('m')));
    assert!(terms[5..25].iter().all(|t| t.starts_with('p')));
    assert!(terms[25..].iter().all(|t| t.starts_with('g')));
    // trong cung nhom: updated_at/id moi hon truoc
    assert_eq!(terms[0], "m04");
}

#[test]
fn muc_ghim_di_truoc_moi_pham_vi_va_dung_gan_day_di_truoc() {
    let s = new_store();
    let p = create_project(&s, "Alfa", None).unwrap();
    let mut pin = en_pt("pinned-global", "Fixo");
    pin.is_pinned = true;
    add_term(&s, &pin).unwrap();
    let a = add_term_in(&s, &Scope::Project(p), &en_pt("proj-a", "A")).unwrap();
    let b = add_term_in(&s, &Scope::Project(p), &en_pt("proj-b", "B")).unwrap();
    add_term_in(&s, &Scope::Meeting(None), &en_pt("meet", "Reuniao")).unwrap();
    mark_used(&s, &[a], "2026-12-05T10:00:00.000Z").unwrap();
    mark_used(&s, &[b], "2026-12-06T10:00:00.000Z").unwrap();
    let ctx = build_context(&s, &req(Some(p), Meeting::Draft)).unwrap();
    assert_eq!(
        src_list(&ctx),
        ["pinned-global", "meet", "proj-b", "proj-a"]
    );
}

#[test]
fn ac_n7_4_2_porto_oporto_muc_hep_hon_thang() {
    let s = new_store();
    let p = create_project(&s, "Viagem", None).unwrap();
    add_term(&s, &NewTerm::translated("Porto", "Porto", "en", "pt-PT")).unwrap();
    add_term_in(&s, &Scope::Project(p), &en_pt("Porto", "Oporto")).unwrap();
    let ctx = build_context(&s, &req(Some(p), Meeting::None)).unwrap();
    assert_eq!(pairs(&ctx), [("Porto".to_string(), "Oporto".to_string())]);
    assert_eq!((ctx.sent, ctx.total), (1, 1));
    assert_eq!(ctx.conflicts.len(), 1);
    let c = &ctx.conflicts[0];
    assert_eq!(
        (c.scope.as_str(), c.winner_scope.as_str(), c.lang_conflict),
        ("global", "project", false)
    );
    // khong co hai cap cung source
    let sources: Vec<_> = pairs(&ctx)
        .into_iter()
        .map(|x| x.0.to_lowercase())
        .collect();
    let mut dedup = sources.clone();
    dedup.dedup();
    assert_eq!(sources, dedup);
}

#[test]
fn ac_n7_7_5_hai_ngon_ngu_nguon_cung_chu_chi_gui_mot_cap() {
    let s = new_store();
    add_term(&s, &NewTerm::translated("pasta", "massa", "en", "pt-PT")).unwrap();
    add_term(&s, &NewTerm::translated("pasta", "dinheiro", "pt", "pt-PT")).unwrap();
    let mut r = req(None, Meeting::None);
    r.listen_langs = vec!["en".into(), "pt".into()];
    let ctx = build_context(&s, &r).unwrap();
    assert_eq!((ctx.sent, ctx.total), (1, 1));
    assert_eq!(ctx.conflicts.len(), 1);
    assert!(ctx.conflicts[0].lang_conflict);
}

#[test]
fn loc_theo_ngon_ngu_dich_va_nghe() {
    let s = new_store();
    add_term(&s, &en_pt("alpha", "alfa")).unwrap();
    add_term(&s, &NewTerm::translated("beta", "beta", "pt", "en")).unwrap(); // chieu nguoc
    add_term(&s, &NewTerm::keep_original("Javis", "en", "pt-PT")).unwrap();
    let ctx = build_context(&s, &req(None, Meeting::None)).unwrap();
    assert_eq!(src_list(&ctx), ["Javis", "alpha"]);
    // keep original: target bang chinh source
    assert!(pairs(&ctx).contains(&("Javis".into(), "Javis".into())));
    let mut back = req(None, Meeting::None);
    back.target_lang = "en".into();
    back.listen_langs = vec!["pt".into()];
    assert_eq!(src_list(&build_context(&s, &back).unwrap()), ["beta"]);
    // tu nhan: listen rong
    let mut auto = req(None, Meeting::None);
    auto.listen_langs = vec![];
    assert_eq!(build_context(&s, &auto).unwrap().sent, 2);
}

#[test]
fn ac_n7_4_3_tat_dung_chung_va_ac_n7_11_2_tat_gui_soniox() {
    let s = new_store();
    let p = create_project(&s, "Alfa", None).unwrap();
    add_term(&s, &en_pt("g", "G")).unwrap();
    add_term_in(&s, &Scope::Project(p), &en_pt("p", "P")).unwrap();
    add_term_in(&s, &Scope::Meeting(None), &en_pt("m", "M")).unwrap();
    set_project_flags(&s, p, false, true, false).unwrap();
    assert_eq!(
        src_list(&build_context(&s, &req(Some(p), Meeting::Draft)).unwrap()),
        ["m", "p"]
    );
    // tat gui Soniox: muc du an va muc cuoc hop cua du an bien mat, Chung (neu bat) van con
    set_project_flags(&s, p, true, false, false).unwrap();
    let ctx = build_context(&s, &req(Some(p), Meeting::Draft)).unwrap();
    assert_eq!(src_list(&ctx), ["g"]);
    // nhung khi khong gui Soniox (vd bao cao kiem) cong tat nay khong chan
    let mut local = req(Some(p), Meeting::Draft);
    local.for_soniox = false;
    assert_eq!(effective(&s, &local).unwrap().len(), 3);
    // khong co du an: khong anh huong
    assert_eq!(
        src_list(&build_context(&s, &req(None, Meeting::None)).unwrap()),
        ["g"]
    );
}

#[test]
fn ac_n7_4_5_khong_du_an_giong_truoc_n7() {
    let s = new_store();
    for i in 0..30 {
        add_term(&s, &en_pt(&format!("t{i}"), &format!("T{i}"))).unwrap();
    }
    let old = build_soniox_context(&s, "pt-PT", &["en".to_string()]).unwrap();
    let new = build_context(&s, &req(None, Meeting::None)).unwrap();
    assert_eq!(
        old.context.as_ref().map(Value::to_string),
        new.context.as_ref().map(Value::to_string)
    );
    assert_eq!(old.sent_ids, new.sent_ids);
}

#[test]
fn ac_n7_9_1_tran_ky_tu_khong_nhat_muc_ngan_hon_va_dem_dung() {
    let s = new_store();
    for i in 0..400 {
        add_term(
            &s,
            &en_pt(
                &format!("term-{i:04}-aaaaaaaaaaaaaaaa"),
                &format!("termo-{i:04}-bbbbbbbbbbbbbbbb"),
            ),
        )
        .unwrap();
    }
    let ctx = build_context(&s, &req(None, Meeting::None)).unwrap();
    assert!(ctx.sent > 0 && ctx.skipped > 0);
    assert_eq!(ctx.sent + ctx.skipped, ctx.total);
    assert_eq!(ctx.total, 400);
    let real = ctx.context.as_ref().unwrap().to_string().chars().count();
    assert!(real <= MAX_CONTEXT_CHARS, "{real}");
    assert_eq!(real, ctx.chars, "bo dem tang dan phai bang do dai that");
    // muc tiep theo sat gioi han: them mot muc ngan hon khong duoc nhat len sau muc khong vua
    let id = add_term(&s, &en_pt("x", "y")).unwrap();
    mark_used(&s, &[id], "2026-01-01T00:00:00.000Z").unwrap(); // dung sau cung? khong, dung truoc nhat
    let ctx2 = build_context(&s, &req(None, Meeting::None)).unwrap();
    assert_eq!(ctx2.sent_ids[0], id);
    assert_eq!(ctx2.sent + ctx2.skipped, 401);
}

#[test]
fn ac_n7_9_5_rong_thi_khong_co_context() {
    let s = new_store();
    let ctx = build_context(&s, &req(None, Meeting::None)).unwrap();
    assert!(ctx.context.is_none());
    assert_eq!((ctx.sent, ctx.skipped, ctx.total, ctx.chars), (0, 0, 0, 0));
}

#[test]
fn ac_n7_9_6_3000_muc_tinh_nhanh() {
    let s = new_store();
    let p = create_project(&s, "Lon", None).unwrap();
    let conn = s.conn();
    // 1000 muc moi pham vi, chen thang de khong ton thoi gian cua add_term_in
    conn.execute_batch("BEGIN").unwrap();
    for i in 0..1000 {
        conn.execute(
            "INSERT INTO glossary_terms (term_source, term_target, is_keep_original, term_kind, added_from, source_lang, target_lang, scope, project_id, session_id, created_at, updated_at)
             VALUES (?1, ?2, 0, 'term', 'csv', 'en', 'pt-PT', 'global', NULL, NULL, '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z')",
            rusqlite::params![format!("g{i}"), format!("G{i}")],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO glossary_terms (term_source, term_target, is_keep_original, term_kind, added_from, source_lang, target_lang, scope, project_id, session_id, created_at, updated_at)
             VALUES (?1, ?2, 0, 'term', 'csv', 'en', 'pt-PT', 'project', ?3, NULL, '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z')",
            rusqlite::params![format!("p{i}"), format!("P{i}"), p],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO glossary_terms (term_source, term_target, is_keep_original, term_kind, added_from, source_lang, target_lang, scope, project_id, session_id, created_at, updated_at)
             VALUES (?1, ?2, 0, 'term', 'csv', 'en', 'pt-PT', 'meeting', NULL, NULL, '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z')",
            rusqlite::params![format!("m{i}"), format!("M{i}")],
        )
        .unwrap();
    }
    conn.execute_batch("COMMIT").unwrap();
    // Cach do (doi o vong sua review N-7): ngan sach 200 ms cua AC la cho BAN RELEASE. Ban debug cham hon nhieu va rat nhay tai may
    // (mot lan do don le cho 234 ms luc may co load average 43 vi nhieu cargo/Playwright chay cung), nen: do 7 lan, lay TRUNG VI
    // (mot lan bi tranh CPU khong lam do), va o ban debug cho he so 5 (1000 ms) de bat loi thuat toan (O(n^2) se tinh bang giay)
    // ma khong do theo tai may. Chay `cargo test --release -p rlt-features --test glossary_n7` de kiem dung 200 ms cua AC.
    let mut ms: Vec<u128> = (0..7)
        .map(|_| {
            let t = Instant::now();
            let ctx = build_context(&s, &req(Some(p), Meeting::Draft)).unwrap();
            let el = t.elapsed().as_millis();
            assert_eq!(ctx.total, 3000);
            assert_eq!(ctx.sent + ctx.skipped, 3000);
            el
        })
        .collect();
    ms.sort_unstable();
    let median = ms[ms.len() / 2];
    let budget: u128 = if cfg!(debug_assertions) { 1000 } else { 200 };
    assert!(median <= budget, "tinh bo hieu luc: trung vi {median} ms > {budget} ms (cac lan do: {ms:?})");
}

#[test]
fn tran_so_muc_moi_pham_vi_va_tran_ghim_va_tran_du_an() {
    let s = new_store();
    let p = create_project(&s, "A", None).unwrap();
    let conn = s.conn();
    conn.execute_batch("BEGIN").unwrap();
    for i in 0..MAX_TERMS {
        conn.execute(
            "INSERT INTO glossary_terms (term_source, term_target, is_keep_original, term_kind, added_from, source_lang, target_lang, scope, created_at, updated_at)
             VALUES (?1, 'x', 0, 'term', 'csv', 'en', 'pt-PT', 'global', '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z')",
            [format!("g{i}")],
        )
        .unwrap();
    }
    conn.execute_batch("COMMIT").unwrap();
    // Chung day, nhung du an van them duoc (tran moi pham vi)
    assert!(matches!(
        add_term(&s, &en_pt("them", "x")),
        Err(FeatureError::Invalid("glossary_full"))
    ));
    add_term_in(&s, &Scope::Project(p), &en_pt("them", "x")).unwrap();
    // ghim toi da 50
    for i in 0..MAX_PINNED {
        let mut t = en_pt(&format!("pin{i}"), "x");
        t.is_pinned = true;
        add_term_in(&s, &Scope::Meeting(None), &t).unwrap();
    }
    let mut t = en_pt("pin-extra", "x");
    t.is_pinned = true;
    assert!(matches!(
        add_term_in(&s, &Scope::Meeting(None), &t),
        Err(FeatureError::Invalid("glossary_pinned_full"))
    ));
    let extra = add_term_in(&s, &Scope::Meeting(None), &en_pt("khong-ghim", "x")).unwrap();
    let cur = get_term(&s, extra).unwrap().unwrap();
    assert!(matches!(
        update_term_full(
            &s,
            extra,
            &TermUpdate {
                term_source: cur.term_source,
                term_target: cur.term_target,
                is_keep_original: false,
                term_kind: "term".into(),
                is_pinned: true
            }
        ),
        Err(FeatureError::Invalid("glossary_pinned_full"))
    ));
    // tran du an: 100
    for i in 1..MAX_PROJECTS {
        create_project(&s, &format!("P{i}"), None).unwrap();
    }
    assert!(matches!(
        create_project(&s, "Du", None),
        Err(FeatureError::Invalid("project_full"))
    ));
}

#[test]
fn du_an_tao_doi_ten_xoa_va_phien_con_nguyen() {
    let s = new_store();
    assert!(matches!(
        create_project(&s, "  ", None),
        Err(FeatureError::Invalid("project_name_length"))
    ));
    assert!(matches!(
        create_project(&s, &"x".repeat(81), None),
        Err(FeatureError::Invalid("project_name_length"))
    ));
    let p = create_project(&s, "Alfa", Some("ghi chu")).unwrap();
    assert!(matches!(
        create_project(&s, "ALFA", None),
        Err(FeatureError::Invalid("project_exists"))
    ));
    for i in 0..40 {
        add_term_in(&s, &Scope::Project(p), &en_pt(&format!("t{i}"), "x")).unwrap();
    }
    session(&s, SID, Some(p));
    session(&s, SID2, Some(p));
    s.insert_caption_line(&NewCaptionLine::speech(
        SID,
        1,
        "mic",
        0,
        "en",
        "hello",
        Some("ola"),
        "pt-PT",
    ))
    .unwrap();
    assert_eq!(project_delete_impact(&s, p).unwrap(), (40, 2));
    update_project(&s, p, "Beta", None).unwrap();
    assert_eq!(
        session_project(&s, SID).unwrap(),
        Some(p),
        "gan theo id, khong theo ten"
    );
    assert_eq!(list_projects(&s).unwrap()[0].name, "Beta");
    assert!(delete_project(&s, p).unwrap());
    assert_eq!(session_project(&s, SID).unwrap(), None);
    assert_eq!(
        s.list_caption_lines(SID).unwrap().len(),
        1,
        "phu de con nguyen"
    );
    assert_eq!(count_terms_in(&s, &Scope::Project(p)).unwrap(), 0);
    assert!(matches!(
        project_delete_impact(&s, p),
        Err(FeatureError::NotFound(_))
    ));
}

#[test]
fn gan_du_an_cho_phien_khong_dong_vao_phu_de_ac_n7_3_2() {
    let s = new_store();
    let p = create_project(&s, "Alfa", None).unwrap();
    session(&s, SID, None);
    s.insert_caption_line(&NewCaptionLine::speech(
        SID,
        1,
        "mic",
        0,
        "en",
        "hello",
        Some("ola"),
        "pt-PT",
    ))
    .unwrap();
    let before = s.list_caption_lines(SID).unwrap();
    set_session_project(&s, SID, Some(p)).unwrap();
    set_session_project(&s, SID, None).unwrap();
    set_session_project(&s, SID, Some(p)).unwrap();
    assert_eq!(s.list_caption_lines(SID).unwrap(), before);
    assert!(matches!(
        set_session_project(&s, SID, Some(9999)),
        Err(FeatureError::NotFound(_))
    ));
    assert!(matches!(
        set_session_project(&s, SID2, Some(p)),
        Err(FeatureError::NotFound(_))
    ));
}

#[test]
fn adopt_drafts_va_xoa_phien_xoa_muc_cuoc_hop_ac_n7_3_4() {
    let s = new_store();
    add_term_in(&s, &Scope::Meeting(None), &en_pt("a", "A")).unwrap();
    add_term_in(&s, &Scope::Meeting(None), &en_pt("b", "B")).unwrap();
    add_term(&s, &en_pt("g", "G")).unwrap();
    session(&s, SID, None);
    assert_eq!(adopt_drafts(&s, SID).unwrap(), 2);
    assert_eq!(count_terms_in(&s, &Scope::Meeting(None)).unwrap(), 0);
    assert_eq!(
        count_terms_in(&s, &Scope::Meeting(Some(SID.into()))).unwrap(),
        2
    );
    // phien khac khong thay muc cua phien nay
    let mut r = req(None, Meeting::Session(SID2.into()));
    assert_eq!(build_context(&s, &r).unwrap().sent, 1);
    r.meeting = Meeting::Session(SID.into());
    assert_eq!(build_context(&s, &r).unwrap().sent, 3);
    s.delete_session(SID).unwrap();
    assert_eq!(
        count_terms_in(&s, &Scope::Meeting(Some(SID.into()))).unwrap(),
        0
    );
    assert_eq!(count_terms(&s).unwrap(), 1);
}

#[test]
fn promote_sao_chep_giu_ban_goc_va_xu_ly_xung_dot_ac_n7_3_5() {
    let s = new_store();
    let p = create_project(&s, "Alfa", None).unwrap();
    let m = add_term_in(&s, &Scope::Meeting(None), &en_pt("Porto", "Oporto")).unwrap();
    let copied = match promote_term(&s, m, &Scope::Project(p), OnConflict::Ask).unwrap() {
        Promoted::Copied(id) => id,
        other => panic!("{other:?}"),
    };
    assert!(get_term(&s, m).unwrap().is_some(), "ban goc con");
    assert_eq!(get_term(&s, copied).unwrap().unwrap().scope, "project");
    // dich da co: Ask va Keep khong doi gi
    update_term(&s, copied, "Porto", Some("Porto Cidade"), false).unwrap();
    for _ in 0..10 {
        assert_eq!(
            promote_term(&s, m, &Scope::Project(p), OnConflict::Ask).unwrap(),
            Promoted::Exists(copied)
        );
        assert_eq!(
            promote_term(&s, m, &Scope::Project(p), OnConflict::Keep).unwrap(),
            Promoted::Exists(copied)
        );
    }
    assert_eq!(count_terms_in(&s, &Scope::Project(p)).unwrap(), 1);
    assert_eq!(
        get_term(&s, copied)
            .unwrap()
            .unwrap()
            .term_target
            .as_deref(),
        Some("Porto Cidade")
    );
    // Replace: thay noi dung, van mot muc
    assert_eq!(
        promote_term(&s, m, &Scope::Project(p), OnConflict::Replace).unwrap(),
        Promoted::Replaced(copied)
    );
    assert_eq!(count_terms_in(&s, &Scope::Project(p)).unwrap(), 1);
    assert_eq!(
        get_term(&s, copied)
            .unwrap()
            .unwrap()
            .term_target
            .as_deref(),
        Some("Oporto")
    );
    // len Chung
    assert!(matches!(
        promote_term(&s, m, &Scope::Global, OnConflict::Ask).unwrap(),
        Promoted::Copied(_)
    ));
}

#[test]
fn sua_day_du_ac_n7_2_2_loai_ghim_va_tu_choi_trung() {
    let s = new_store();
    let a = add_term(&s, &en_pt("alpha", "alfa")).unwrap();
    let b = add_term(&s, &en_pt("beta", "beta")).unwrap();
    update_term_full(
        &s,
        a,
        &TermUpdate {
            term_source: "Alpha".into(),
            term_target: None,
            is_keep_original: true,
            term_kind: "product".into(),
            is_pinned: true,
        },
    )
    .unwrap();
    let t = get_term(&s, a).unwrap().unwrap();
    assert_eq!(
        (t.term_kind.as_str(), t.is_pinned, t.is_keep_original),
        ("product", true, true)
    );
    assert!(t.term_target.is_none());
    // sua thanh chu trung muc khac cung pham vi: tu choi
    assert!(matches!(
        update_term(&s, b, "ALPHA", Some("x"), false),
        Err(FeatureError::Duplicate(id)) if id == a
    ));
    // sua giu nguyen chinh minh khong phai trung
    update_term(&s, a, "Alpha", None, true).unwrap();
    assert!(matches!(
        update_term_full(
            &s,
            b,
            &TermUpdate {
                term_source: "beta".into(),
                term_target: Some("x".into()),
                is_keep_original: false,
                term_kind: "khong-hop-le".into(),
                is_pinned: false
            }
        ),
        Err(FeatureError::Invalid("glossary_constraint"))
    ));
}

#[test]
fn bbo_dem_gui_ghi_vao_phien() {
    let s = new_store();
    session(&s, SID, None);
    set_vocabulary_counts(&s, SID, 35, 4).unwrap();
    let (a, b): (i64, i64) = s
        .conn()
        .query_row(
            "SELECT vocabulary_sent_count, vocabulary_skipped_count FROM sessions WHERE session_id = ?1",
            [SID],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!((a, b), (35, 4));
    assert!(matches!(set_vocabulary_counts(&s, SID2, 1, 1), Ok(())));
}

// ------------------------------------------------------------------ CSV

fn defaults() -> CsvDefaults {
    CsvDefaults {
        source_lang: "en".into(),
        target_lang: "pt-PT".into(),
    }
}

#[test]
fn csv_hai_cot_cu_va_tieu_de_cu_van_chay() {
    let s = new_store();
    let r = import_csv_in(
        &s,
        &Scope::Global,
        "en,pt\nDeployment,Implantação\nJavis,\n\"a, b\",\"c \"\"d\"\"\"\n",
        &defaults(),
    )
    .unwrap();
    assert_eq!(r.imported, 3);
    let all = list_terms(&s).unwrap();
    assert!(all
        .iter()
        .any(|t| t.term_source == "a, b" && t.term_target.as_deref() == Some("c \"d\"")));
    assert!(all
        .iter()
        .any(|t| t.term_source == "Javis" && t.is_keep_original));
    // khong tieu de
    let r2 = import_csv_in(&s, &Scope::Global, "x1,y1\nx2,y2", &defaults()).unwrap();
    assert_eq!(r2.imported, 2);
}

#[test]
fn csv_cot_theo_ten_va_cham_phay_va_vao_dung_pham_vi() {
    let s = new_store();
    let p = create_project(&s, "Alfa", None).unwrap();
    let csv = "\u{feff}Source;Target;KIND;pinned;source_lang;target_lang\nPorto;Oporto;product;yes;en;pt-PT\nAna;;person;0;;\nbad;x;lixo;0;;\nbad2;x;term;talvez;;\n,;\n";
    let r = import_csv_in(&s, &Scope::Project(p), csv, &defaults()).unwrap();
    assert_eq!(r.imported, 2, "{r:?}");
    assert_eq!(r.invalid_lines, vec![4, 5, 6]);
    assert_eq!(count_terms(&s).unwrap(), 0, "chi vao du an");
    let ts = list_terms_in(&s, &Scope::Project(p)).unwrap();
    let porto = ts.iter().find(|t| t.term_source == "Porto").unwrap();
    assert_eq!(
        (
            porto.term_kind.as_str(),
            porto.is_pinned,
            porto.added_from.as_str()
        ),
        ("product", true, "csv")
    );
    let ana = ts.iter().find(|t| t.term_source == "Ana").unwrap();
    assert!(ana.is_keep_original);
    assert_eq!(ana.term_kind, "person");
}

#[test]
fn csv_dinh_dang_xau_kich_thuoc_va_khong_phai_van_ban() {
    let s = new_store();
    assert!(matches!(
        import_csv_in(
            &s,
            &Scope::Global,
            "source,target;kind\nx,y;term",
            &defaults()
        ),
        Err(FeatureError::Invalid("csv_format"))
    ));
    assert_eq!(count_terms(&s).unwrap(), 0);
    let big = vec![b'a'; MAX_CSV_BYTES + 1];
    assert!(matches!(
        import_csv_bytes_in(&s, &Scope::Global, &big, &defaults()),
        Err(FeatureError::Invalid("csv_too_large"))
    ));
    assert!(matches!(
        import_csv_bytes_in(
            &s,
            &Scope::Global,
            &[0x89, b'P', b'N', b'G', 0, 1],
            &defaults()
        ),
        Err(FeatureError::Invalid("csv_not_text"))
    ));
    assert!(matches!(
        import_csv_bytes_in(&s, &Scope::Global, &[0xff, 0xfe, b'a'], &defaults()),
        Err(FeatureError::Invalid("csv_not_text"))
    ));
    // pham vi khong ton tai
    assert!(matches!(
        import_csv_in(&s, &Scope::Project(77), "a,b", &defaults()),
        Err(FeatureError::NotFound(_))
    ));
    // ngoac kep khong dong -> dong sai, khong nhap
    let r = import_csv_in(&s, &Scope::Global, "a,\"b\nc,d", &defaults()).unwrap();
    assert_eq!((r.imported, r.invalid_lines.clone()), (1, vec![1]));
}

#[test]
fn csv_tran_hoan_tac_toan_bo_ac_n7_5_5() {
    let s = new_store();
    for i in 0..(MAX_TERMS - 3) {
        add_term(&s, &en_pt(&format!("seed{i}"), "x")).unwrap();
    }
    let csv: String = (0..10).map(|i| format!("new{i},N{i}\n")).collect();
    assert!(matches!(
        import_csv_in(&s, &Scope::Global, &csv, &defaults()),
        Err(FeatureError::Invalid("glossary_full"))
    ));
    assert_eq!(
        count_terms(&s).unwrap(),
        MAX_TERMS - 3,
        "khong nhap mot nua"
    );
}

#[test]
fn csv_dong_trung_va_dong_hong_duoc_bao_so_dong() {
    let s = new_store();
    add_term(&s, &en_pt("dup", "x")).unwrap();
    let csv = "source,target\nok,Ok\nDUP,y\n,z\n".to_string()
        + &"x".repeat(201)
        + ",y\nonly-one-col\nok2,\n";
    let r = import_csv_in(&s, &Scope::Global, &csv, &defaults()).unwrap();
    assert_eq!(r.imported, 2, "{r:?}");
    assert_eq!(r.duplicate_lines, vec![3]);
    assert_eq!(r.invalid_lines, vec![4, 5, 6]);
}

#[test]
fn csv_xuat_nhap_vong_tron_1000_muc_pt_pt_ac_n7_6_2() {
    let src = new_store();
    let p = create_project(&src, "Origem", None).unwrap();
    let words = [
        "ação",
        "coração",
        "não",
        "José",
        "Évora",
        "pão",
        "ç",
        "ôntem",
    ];
    let kinds = ["term", "person", "organization", "product"];
    let conn = src.conn();
    conn.execute_batch("BEGIN").unwrap();
    for i in 0..1000usize {
        let w = words[i % words.len()];
        let source = match i % 7 {
            0 => format!("={w} {i}"),
            1 => format!("'+{w} {i}"),
            2 => format!("{w}, \"{i}\""),
            3 => format!("-{w}{i}"),
            _ => format!("{w} {i}"),
        };
        let keep = i % 11 == 0;
        conn.execute(
            "INSERT INTO glossary_terms (term_source, term_target, is_keep_original, term_kind, added_from, source_lang, target_lang, scope, project_id, is_pinned, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, 'manual', ?5, ?6, 'project', ?7, ?8, '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z')",
            rusqlite::params![
                source,
                if keep { None } else { Some(format!("@{w}; {i}\"x\"")) },
                keep as i64,
                kinds[i % 4],
                if i % 2 == 0 { "en" } else { "pt-PT" },
                if i % 2 == 0 { "pt-PT" } else { "en" },
                p,
                (i % 30 == 0) as i64
            ],
        )
        .unwrap();
    }
    conn.execute_batch("COMMIT").unwrap();
    let t = Instant::now();
    let csv = export_csv(&src, &Scope::Project(p)).unwrap();
    assert!(t.elapsed().as_secs_f32() <= 2.0);
    assert!(csv.starts_with("\u{feff}source,target,kind,pinned,source_lang,target_lang\r\n"));
    // cong thuc duoc bao ve khi xuat
    assert!(csv.contains("\r\n'=ação 0,"));
    let dst = new_store();
    let q = create_project(&dst, "Destino", None).unwrap();
    let r = import_csv_in(&dst, &Scope::Project(q), &csv, &defaults()).unwrap();
    assert_eq!(
        (r.imported, r.duplicate_lines.len(), r.invalid_lines.len()),
        (1000, 0, 0),
        "{r:?}"
    );
    let key = |t: &GlossaryTerm| {
        (
            t.term_source.clone(),
            t.term_target.clone(),
            t.is_keep_original,
            t.term_kind.clone(),
            t.is_pinned,
            t.source_lang.clone(),
            t.target_lang.clone(),
        )
    };
    let mut a: Vec<_> = list_terms_in(&src, &Scope::Project(p))
        .unwrap()
        .iter()
        .map(key)
        .collect();
    let mut b: Vec<_> = list_terms_in(&dst, &Scope::Project(q))
        .unwrap()
        .iter()
        .map(key)
        .collect();
    a.sort();
    b.sort();
    assert_eq!(a, b, "0 chenh lech");
}

#[test]
fn csv_import_giu_dau_nhay_hop_le_khong_bi_go() {
    let s = new_store();
    // `'hello` khong phai cong thuc nen khong bi go dau '
    import_csv_in(&s, &Scope::Global, "source,target\n'hello,x\n", &defaults()).unwrap();
    assert_eq!(list_terms(&s).unwrap()[0].term_source, "'hello");
}

#[test]
fn ac_n7_11_5_loi_khong_chua_chu_thuat_ngu() {
    // So lieu gui/khong gui chi la so; ma loi la ma on dinh, khong chen noi dung nguoi dung.
    let s = new_store();
    let secret = "ChuoiDoDuyNhat-9f3a";
    add_term(&s, &en_pt(secret, "x")).unwrap();
    let e = add_term(&s, &en_pt(secret, "y")).unwrap_err();
    assert!(!e.to_string().contains(secret));
    let e = import_csv_in(&s, &Scope::Global, "a,b;c", &defaults()).unwrap_err();
    assert!(!e.to_string().contains("a,b"));
}

// ------------------------------------------------------------------ Bao cao kiem

fn add_lines(s: &Store, sid: &str, rows: &[(&str, Option<&str>)]) {
    for (i, (src, dst)) in rows.iter().enumerate() {
        s.insert_caption_line(&NewCaptionLine::speech(
            sid,
            i as i64 + 1,
            "mic",
            i as i64 * 1000,
            "en",
            src,
            *dst,
            "pt-PT",
        ))
        .unwrap();
    }
}

#[test]
fn bao_cao_kiem_dem_dung_ranh_gioi_chu_va_dong_chua_khop() {
    let s = new_store();
    let p = create_project(&s, "Alfa", None).unwrap();
    session(&s, SID, Some(p));
    add_term_in(&s, &Scope::Project(p), &en_pt("Porto", "Oporto")).unwrap();
    let mut pin = en_pt("deploy", "implantação");
    pin.is_pinned = true;
    add_term(&s, &pin).unwrap();
    add_term(&s, &NewTerm::keep_original("Javis", "en", "pt-PT")).unwrap(); // khong co ban dich: khong kiem
    add_lines(
        &s,
        SID,
        &[
            ("We are in Porto today", Some("Estamos no Oporto hoje")), // khop
            ("porto is nice", Some("o porto é bom")),                  // co nguon, thieu ban dich
            ("Portopia is far", Some("Oporto longe")), // khong tinh: khong dung ranh gioi
            ("We deploy it", Some("Nós fazemos a implantação")), // khop
            ("deploy, deploy", None),                  // chua dich
        ],
    );
    let rows = check_session(&s, SID).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].term.term_source, "deploy", "ghim len dau");
    assert_eq!((rows[0].source_lines, rows[0].matched_lines), (2, 1));
    assert_eq!((rows[1].source_lines, rows[1].matched_lines), (2, 1));
    let bad = check_session_lines(&s, SID, rows[1].term.glossary_term_id).unwrap();
    assert_eq!(bad.len(), 1);
    assert_eq!(bad[0].source_text.as_deref(), Some("porto is nice"));
    assert!(matches!(
        check_session(&s, SID2),
        Err(FeatureError::NotFound(_))
    ));
}

#[test]
fn bao_cao_kiem_bo_hieu_luc_gom_ca_muc_cuoc_hop_va_ton_trong_dung_chung() {
    let s = new_store();
    let p = create_project(&s, "Alfa", None).unwrap();
    session(&s, SID, Some(p));
    add_term(&s, &en_pt("alpha", "alfa")).unwrap();
    s.insert_caption_line(&NewCaptionLine::speech(
        SID,
        1,
        "mic",
        0,
        "en",
        "alpha beta",
        Some("alfa beta"),
        "pt-PT",
    ))
    .unwrap();
    add_term_in(
        &s,
        &Scope::Meeting(Some(SID.into())),
        &en_pt("beta", "beta"),
    )
    .unwrap();
    assert_eq!(check_session(&s, SID).unwrap().len(), 2);
    set_project_flags(&s, p, false, false, false).unwrap();
    // tat Chung: chi con muc cuoc hop (cong tat Soniox khong chan bao cao cuc bo)
    let rows = check_session(&s, SID).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].term.term_source, "beta");
}

#[test]
fn ac_n7_8_5_200_thuat_ngu_2000_dong_duoi_3_giay() {
    let s = new_store();
    session(&s, SID, None);
    let conn = s.conn();
    conn.execute_batch("BEGIN").unwrap();
    for i in 0..200 {
        conn.execute(
            "INSERT INTO glossary_terms (term_source, term_target, is_keep_original, term_kind, added_from, source_lang, target_lang, scope, created_at, updated_at)
             VALUES (?1, ?2, 0, 'term', 'csv', 'en', 'pt-PT', 'global', '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z')",
            rusqlite::params![format!("termo{i}"), format!("palavra{i}")],
        )
        .unwrap();
    }
    conn.execute_batch("COMMIT").unwrap();
    let rows: Vec<(String, Option<String>)> = (0..2000)
        .map(|i| {
            let k = i % 200;
            (
                format!(
                    "linha {i} com termo{k} e termo{} no meio do texto longo para varrer",
                    (k + 1) % 200
                ),
                if i % 3 == 0 {
                    Some(format!("linha com palavra{k}"))
                } else {
                    Some("sem nada".to_string())
                },
            )
        })
        .collect();
    let refs: Vec<(&str, Option<&str>)> = rows
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_deref()))
        .collect();
    add_lines(&s, SID, &refs);
    let t = Instant::now();
    let out = check_session(&s, SID).unwrap();
    let el = t.elapsed();
    assert_eq!(out.len(), 200);
    // termo0 aparece em 20 linhas como termo{k} e 20 como vizinho (k+1)
    let t0 = out.iter().find(|r| r.term.term_source == "termo0").unwrap();
    assert_eq!(t0.source_lines, 20);
    assert!(el.as_secs_f32() <= 3.0, "{el:?} (ban debug)");
}

#[test]
fn tu_moi_gap_chi_tinh_da_biet_trong_bo_hieu_luc_cua_phien() {
    let s = new_store();
    let p = create_project(&s, "Alfa", None).unwrap();
    let other = create_project(&s, "Beta", None).unwrap();
    session(&s, SID, Some(p));
    add_term_in(
        &s,
        &Scope::Project(p),
        &NewTerm::keep_original("Zorbax", "en", "pt-PT"),
    )
    .unwrap();
    add_term_in(
        &s,
        &Scope::Project(other),
        &NewTerm::keep_original("Quillon", "en", "pt-PT"),
    )
    .unwrap();
    let lines: Vec<String> = (0..3)
        .map(|_| "we met Zorbax and Quillon today".to_string())
        .collect();
    let refs: Vec<(&str, Option<&str>)> = lines.iter().map(|l| (l.as_str(), None)).collect();
    add_lines(&s, SID, &refs);
    detect_new_words(&s, SID, "en", "2026-12-06T10:00:00.000Z").unwrap();
    let got: Vec<String> = list_new_word_suggestions(&s, SID)
        .unwrap()
        .into_iter()
        .map(|x| x.0)
        .collect();
    assert!(
        !got.iter().any(|w| w == "Zorbax"),
        "da co trong du an cua phien"
    );
    assert!(
        got.iter().any(|w| w == "Quillon"),
        "muc cua du an khac khong tinh la da biet: {got:?}"
    );
}
