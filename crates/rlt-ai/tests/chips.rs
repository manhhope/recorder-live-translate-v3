//! Hanh dong nhanh tu cau hinh (US-160..US-165): moi thao tac tren kho chip, gioi han, bien, xem truoc, cai dat.
//! Chay tren kho SQLite trong bo nho; khong goi mang.

use rlt_ai::chips::{self, ChipInput};
use rlt_ai::settings::{self, AiSettingsInput, ReplyLangMode};
use rlt_store::{NewCaptionLine, NewSession, Store};

const SID: &str = "22222222-2222-4222-8222-222222222222";

fn store() -> Store {
    Store::open_in_memory().unwrap()
}

fn store_with_session() -> Store {
    let st = store();
    st.create_session(&NewSession::new(SID, "Hop", "2026-11-14T10:00:00.000Z", "vi"))
        .unwrap();
    for (i, t) in ["Budget approved.", "Ana will send the report."].iter().enumerate() {
        let i = i as i64 + 1;
        st.insert_caption_line(&NewCaptionLine::speech(
            SID,
            i,
            "system",
            i * 60_000,
            "en",
            t,
            Some("ban dich"),
            "vi",
        ))
        .unwrap();
    }
    st
}

fn input(id: Option<i64>, name: &str, prompt: &str, window: i64) -> ChipInput {
    ChipInput {
        id,
        name: name.into(),
        prompt: prompt.into(),
        window_minutes: window,
    }
}

fn err(r: rlt_ai::Result<impl std::fmt::Debug>) -> String {
    r.expect_err("phai loi").code().to_string()
}

fn names(st: &Store) -> Vec<String> {
    chips::list(st)
        .unwrap()
        .into_iter()
        .map(|c| {
            c.name
                .unwrap_or_else(|| chips::default_name(c.origin.as_deref().unwrap(), Some("en")).unwrap().into())
        })
        .collect()
}

// ---------- mac dinh ----------

#[test]
fn ba_chip_co_san_dung_thu_tu_va_prompt_mac_dinh() {
    let st = store();
    let l = chips::list(&st).unwrap();
    assert_eq!(l.len(), 3);
    assert_eq!(
        l.iter().map(|c| c.origin.as_deref().unwrap()).collect::<Vec<_>>(),
        ["summary", "explain", "action_items"]
    );
    assert!(l.iter().all(|c| c.prompt_is_default && !c.can_reset && c.window_minutes == 0));
    assert!(l[0].prompt.starts_with("Summarise this transcript in 5 bullet points"));
    assert!(l.iter().all(|c| c.prompt.ends_with("Reply in %reply_lang%.")));
}

#[test]
fn chip_what_now_them_tu_menu_mau_khong_bat_san() {
    let st = store();
    assert!(!names(&st).contains(&"What now".to_string()));
    let c = chips::add_template(&st, "what_now", Some("en")).unwrap();
    assert_eq!(c.origin.as_deref(), Some("what_now"));
    assert_eq!(c.window_minutes, 10);
    assert!(c.prompt_is_default && !c.can_reset);
    assert!(c.prompt.contains("%reply_langs%"));
    assert!(c.prompt.contains("%recent_minutes%") || c.prompt.contains("%speakers%"));
    // them lan nua: trung ten
    assert_eq!(err(chips::add_template(&st, "what_now", Some("en"))), "chip_name_dup");
    // nguon la khong ho tro
    assert_eq!(err(chips::add_template(&st, "summary", Some("en"))), "chip_invalid");
}

#[test]
fn prompt_what_now_vuot_qua_kiem_tra_va_dai_khong_qua_1000() {
    let st = store();
    let c = chips::add_template(&st, "what_now", Some("en")).unwrap();
    assert!(c.prompt.chars().count() <= 1000);
    let issues =
        chips::validate(&st, Some(c.id), "What now", &c.prompt, c.window_minutes, Some("en")).unwrap();
    assert!(issues.is_empty(), "{issues:?}");
}

// ---------- them, sua ----------

#[test]
fn them_chip_tu_tao_xuong_cuoi_va_sua_giu_vi_tri() {
    let st = store();
    let a = chips::save(&st, &input(None, "  Risks   list ", "List the risks.", 5), Some("en")).unwrap();
    assert_eq!(a.name.as_deref(), Some("Risks list"), "gop khoang trang");
    assert_eq!((a.position, a.origin.clone(), a.window_minutes), (3, None, 5));
    let b = chips::save(&st, &input(Some(a.id), "Risks", "List risks and owners.", 7), Some("en")).unwrap();
    assert_eq!((b.id, b.position, b.window_minutes), (a.id, 3, 7));
    assert_eq!(b.prompt, "List risks and owners.");
    assert!(!b.can_reset, "chip tu tao khong co mac dinh de reset");
}

#[test]
fn sua_chip_co_nguon_giu_null_khi_bang_mac_dinh() {
    let st = store();
    let s = chips::list(&st).unwrap()[0].clone();
    // luu lai dung ten va prompt mac dinh: van theo mac dinh
    let same = chips::save(&st, &input(Some(s.id), "Summarise", &s.prompt, 0), Some("en")).unwrap();
    assert!(same.prompt_is_default && same.name.is_none() && !same.can_reset);
    // doi ten sang ten pt-PT mac dinh cung duoc coi la mac dinh
    let pt = chips::save(&st, &input(Some(s.id), "Resumir", &s.prompt, 0), Some("pt-PT")).unwrap();
    assert!(pt.name.is_none());
    // sua that su
    let e = chips::save(&st, &input(Some(s.id), "Tom tat", "Short.", 15), Some("en")).unwrap();
    assert_eq!(e.name.as_deref(), Some("Tom tat"));
    assert!(!e.prompt_is_default && e.can_reset);
}

#[test]
fn sua_chip_khong_ton_tai_bao_not_found() {
    let st = store();
    assert_eq!(err(chips::save(&st, &input(Some(999), "X", "x", 0), Some("en"))), "chip_not_found");
    assert_eq!(err(chips::delete(&st, 999)), "chip_not_found");
    assert_eq!(err(chips::reset(&st, 999)), "chip_not_found");
    assert_eq!(err(chips::move_chip(&st, 999, 1)), "chip_not_found");
}

// ---------- gioi han ----------

#[test]
fn gioi_han_ten_1_24_25_ky_tu() {
    let st = store();
    assert!(chips::save(&st, &input(None, "A", "p", 0), Some("en")).is_ok());
    assert!(chips::save(&st, &input(None, &"b".repeat(24), "p", 0), Some("en")).is_ok());
    assert_eq!(err(chips::save(&st, &input(None, &"c".repeat(25), "p", 0), Some("en"))), "chip_name_long");
    assert_eq!(err(chips::save(&st, &input(None, "   ", "p", 0), Some("en"))), "chip_name_empty");
}

#[test]
fn gioi_han_prompt_1000_1001_ky_tu_va_rong() {
    let st = store();
    assert!(chips::save(&st, &input(None, "Long", &"x".repeat(1000), 0), Some("en")).is_ok());
    assert_eq!(
        err(chips::save(&st, &input(None, "Longer", &"x".repeat(1001), 0), Some("en"))),
        "chip_prompt_long"
    );
    assert_eq!(err(chips::save(&st, &input(None, "Empty", "  \n ", 0), Some("en"))), "chip_prompt_empty");
}

#[test]
fn gioi_han_khung_thoi_gian_0_120_121() {
    let st = store();
    assert!(chips::save(&st, &input(None, "W0", "p", 0), Some("en")).is_ok());
    assert!(chips::save(&st, &input(None, "W120", "p", 120), Some("en")).is_ok());
    assert_eq!(err(chips::save(&st, &input(None, "W121", "p", 121), Some("en"))), "chip_window_range");
    assert_eq!(err(chips::save(&st, &input(None, "Wneg", "p", -1), Some("en"))), "chip_window_range");
}

#[test]
fn toi_da_8_chip_chip_thu_9_bi_chan() {
    let st = store();
    for i in 0..5 {
        chips::save(&st, &input(None, &format!("C{i}"), "p", 0), Some("en")).unwrap();
    }
    assert_eq!(chips::list(&st).unwrap().len(), 8);
    assert_eq!(err(chips::save(&st, &input(None, "C9", "p", 0), Some("en"))), "chip_limit_reached");
    assert_eq!(err(chips::add_template(&st, "what_now", Some("en"))), "chip_limit_reached");
    // sua chip khi da du 8 van duoc
    let id = chips::list(&st).unwrap()[7].id;
    assert!(chips::save(&st, &input(Some(id), "Renamed", "p2", 1), Some("en")).is_ok());
}

#[test]
fn ten_trung_khong_phan_biet_hoa_thuong_ke_ca_ten_mac_dinh() {
    let st = store();
    assert_eq!(err(chips::save(&st, &input(None, "summarise", "p", 0), Some("en"))), "chip_name_dup");
    let a = chips::save(&st, &input(None, "Mine", "p", 0), Some("en")).unwrap();
    assert_eq!(err(chips::save(&st, &input(None, "MINE", "p", 0), Some("en"))), "chip_name_dup");
    // sua chinh no, doi hoa thuong: khong tinh trung voi chinh no
    assert!(chips::save(&st, &input(Some(a.id), "MINE", "p", 0), Some("en")).is_ok());
}

// ---------- bien ----------

#[test]
fn bien_la_bao_ten_sai_va_goi_y_bien_gan_nhat() {
    let st = store();
    let issues = chips::validate(&st, None, "V", "Use %targt_lang% and %abc% and %abc%", 0, Some("en")).unwrap();
    let u = issues.iter().find(|i| i.code == "var_unknown").unwrap();
    assert_eq!(u.names, vec!["targt_lang", "abc"]);
    assert_eq!(u.hint, Some("target_lang"));
    assert_eq!(
        err(chips::save(&st, &input(None, "V", "Use %targt_lang%", 0), Some("en"))),
        "chip_var_unknown"
    );
}

#[test]
fn phan_tram_don_va_doi_khong_phai_bien() {
    let st = store();
    assert!(chips::save(&st, &input(None, "Pct", "Raise by 50% and keep %%abc%% literal", 0), Some("en")).is_ok());
}

#[test]
fn truong_hop_xau_nhat_1500_mot_lan_ok_bon_lan_bi_chan() {
    let st = store();
    // %speakers% toi da 418 ky tu: 1 lan ~ 418 + ngu canh, 4 lan > 1500
    let one = format!("Participants: %speakers% {}", "x".repeat(900));
    assert!(chips::save(&st, &input(None, "One", &one, 0), Some("en")).is_ok());
    let four = "%speakers% %speakers% %speakers% %speakers%";
    let issues = chips::validate(&st, None, "Four", four, 0, Some("en")).unwrap();
    let e = issues.iter().find(|i| i.code == "expanded").expect("expanded");
    assert!(e.n.unwrap() > 1500);
    assert_eq!(err(chips::save(&st, &input(None, "Four", four, 0), Some("en"))), "chip_expanded");
}

// ---------- xoa, sap xep, reset, khoi phuc ----------

#[test]
fn xoa_tung_chip_ke_ca_ba_chip_co_san_cho_phep_khong_chip() {
    let st = store();
    for c in chips::list(&st).unwrap() {
        chips::delete(&st, c.id).unwrap();
    }
    assert!(chips::list(&st).unwrap().is_empty());
    // them lai tu 0 van duoc, vi tri bat dau 0
    let a = chips::save(&st, &input(None, "Again", "p", 0), Some("en")).unwrap();
    assert_eq!(a.position, 0);
}

#[test]
fn xoa_giua_danh_so_lai_vi_tri_lien_tuc() {
    let st = store();
    let mid = chips::list(&st).unwrap()[1].id;
    chips::delete(&st, mid).unwrap();
    let l = chips::list(&st).unwrap();
    assert_eq!(l.iter().map(|c| c.position).collect::<Vec<_>>(), [0, 1]);
    assert_eq!(names(&st), ["Summarise", "Action items"]);
}

#[test]
fn doi_cho_len_xuong_va_o_bien_khong_doi() {
    let st = store();
    let ids: Vec<i64> = chips::list(&st).unwrap().iter().map(|c| c.id).collect();
    let l = chips::move_chip(&st, ids[2], -1).unwrap();
    assert_eq!(l.iter().map(|c| c.id).collect::<Vec<_>>(), [ids[0], ids[2], ids[1]]);
    let l = chips::move_chip(&st, ids[0], -1).unwrap();
    assert_eq!(l[0].id, ids[0], "o dau len nua khong doi");
    let l = chips::move_chip(&st, ids[1], 1).unwrap();
    assert_eq!(l[2].id, ids[1], "o cuoi xuong nua khong doi");
    assert_eq!(err(chips::move_chip(&st, ids[0], 2)), "chip_invalid");
    // vi tri van lien tuc
    assert_eq!(l.iter().map(|c| c.position).collect::<Vec<_>>(), [0, 1, 2]);
}

#[test]
fn reset_dua_ten_prompt_khung_ve_mac_dinh_giu_vi_tri() {
    let st = store();
    chips::add_template(&st, "what_now", Some("en")).unwrap();
    for c in chips::list(&st).unwrap() {
        let before = c.position;
        // 3 kieu sua: ten, prompt, khung
        chips::save(&st, &input(Some(c.id), "Custom name", "Custom prompt.", 33), Some("en")).unwrap();
        let edited = chips::get(&st, c.id).unwrap();
        assert!(edited.can_reset);
        let r = chips::reset(&st, c.id).unwrap();
        assert!(r.name.is_none() && r.prompt_is_default && !r.can_reset);
        assert_eq!(r.window_minutes, chips::default_window(c.origin.as_deref().unwrap()));
        assert_eq!(r.position, before);
        assert_eq!(r.prompt, chips::default_prompt(c.origin.as_deref().unwrap()).unwrap());
    }
}

#[test]
fn reset_chi_ten_hoac_chi_khung_cung_dua_ve_mac_dinh() {
    let st = store();
    let s = chips::list(&st).unwrap()[0].clone();
    chips::save(&st, &input(Some(s.id), "Summarise", &s.prompt, 25), Some("en")).unwrap();
    assert!(chips::get(&st, s.id).unwrap().can_reset, "chi doi khung");
    assert_eq!(chips::reset(&st, s.id).unwrap().window_minutes, 0);
    chips::save(&st, &input(Some(s.id), "Tom tat", &s.prompt, 0), Some("en")).unwrap();
    assert!(chips::get(&st, s.id).unwrap().can_reset, "chi doi ten");
}

#[test]
fn reset_chip_tu_tao_bao_khong_co_mac_dinh() {
    let st = store();
    let a = chips::save(&st, &input(None, "Mine", "p", 0), Some("en")).unwrap();
    assert_eq!(err(chips::reset(&st, a.id)), "chip_no_default");
}

#[test]
fn khoi_phuc_ba_chip_co_san_giu_chip_khac_va_don_xuong_sau() {
    let st = store();
    let all = chips::list(&st).unwrap();
    // sua 1 chip, xoa 1 chip, them chip tu tao
    chips::save(&st, &input(Some(all[0].id), "Edited", "x", 9), Some("en")).unwrap();
    chips::delete(&st, all[2].id).unwrap();
    let mine = chips::save(&st, &input(None, "Mine", "p", 0), Some("en")).unwrap();
    let l = chips::restore_defaults(&st).unwrap();
    assert_eq!(
        l.iter().map(|c| c.origin.clone()).collect::<Vec<_>>(),
        [Some("summary".into()), Some("explain".into()), Some("action_items".into()), None]
    );
    assert!(l[..3].iter().all(|c| c.prompt_is_default && c.name.is_none() && !c.can_reset));
    assert_eq!(l[3].id, mine.id);
    assert_eq!(l.iter().map(|c| c.position).collect::<Vec<_>>(), [0, 1, 2, 3]);
}

#[test]
fn khoi_phuc_bi_chan_khi_tong_vuot_8_va_khong_doi_gi() {
    let st = store();
    for c in chips::list(&st).unwrap() {
        chips::delete(&st, c.id).unwrap();
    }
    for i in 0..8 {
        chips::save(&st, &input(None, &format!("C{i}"), "p", 0), Some("en")).unwrap();
    }
    let before = chips::list(&st).unwrap();
    assert_eq!(chips::count_after_restore(&st).unwrap(), 11);
    assert_eq!(err(chips::restore_defaults(&st)), "chip_limit_reached");
    assert_eq!(chips::list(&st).unwrap(), before);
}

// ---------- xem truoc va gui: cung mot ham thay bien ----------

#[test]
fn xem_truoc_mau_va_xem_truoc_phien_gan_nhat() {
    let st = store_with_session();
    let sample = chips::preview(&st, "Reply in %reply_lang% in %source_lang%.", 0, None, true, Some("en")).unwrap();
    assert_eq!(sample.source, "sample");
    let text: String = sample.segments.iter().map(|s| s.text.clone()).collect();
    assert_eq!(text, "Reply in Vietnamese in English.");
    assert_eq!(sample.len, text.chars().count());
    let latest = chips::preview(&st, "Reply in %reply_lang%.", 0, Some(SID), true, Some("en")).unwrap();
    assert_eq!(latest.source, "latest");
    assert_eq!(chips::latest_session_id(&st).unwrap().as_deref(), Some(SID));
}

#[test]
fn xem_truoc_bao_bien_la_va_do_dai_xau_nhat_khong_goi_mang() {
    let st = store();
    let p = chips::preview(&st, "Hi %nope%", 0, None, true, Some("en")).unwrap();
    assert_eq!(p.issues[0].code, "var_unknown");
    assert!(p.segments.iter().any(|s| s.kind == "unknown"));
    let long = chips::preview(&st, "%speakers% %speakers% %speakers% %speakers%", 0, None, true, Some("en")).unwrap();
    assert!(long.issues.iter().any(|i| i.code == "expanded"));
}

#[test]
fn gui_bang_chip_giong_xem_truoc_va_chup_nhan() {
    let st = store_with_session();
    let c = chips::save(&st, &input(None, "Risks", "Risks in %target_lang% from %source_lang% (%reply_lang%).", 0), Some("en")).unwrap();
    let pv = chips::preview(&st, &c.prompt, 0, Some(SID), true, Some("en")).unwrap();
    let preview_text: String = pv.segments.iter().map(|s| s.text.clone()).collect();
    let r = chips::resolve(&st, c.id, SID, Some("en"), true).unwrap();
    assert_eq!(r.content, preview_text);
    assert_eq!(r.kind, "custom");
    assert_eq!(r.label, "Risks");
    // chip co nguon: nhan theo ngon ngu giao dien luc gui
    let s = chips::list(&st).unwrap()[0].clone();
    assert_eq!(chips::resolve(&st, s.id, SID, Some("pt-PT"), true).unwrap().label, "Resumir");
    assert_eq!(chips::resolve(&st, s.id, SID, Some("en"), true).unwrap().kind, "summary");
}

#[test]
fn chip_what_now_gui_tra_loi_hai_ngon_ngu_theo_reply_langs() {
    let st = store_with_session();
    let w = chips::add_template(&st, "what_now", Some("en")).unwrap();
    let r = chips::resolve(&st, w.id, SID, Some("en"), true).unwrap();
    assert!(r.content.chars().count() <= 1500);
    assert!(!r.content.contains('%') || r.content.contains("%%"), "con bien chua thay: {}", r.content);
    assert!(r.content.contains("Vietnamese") && r.content.contains("English"));
    assert_eq!(r.kind, "what_now");
}

// ---------- cai dat: ten toi, ngon ngu tra loi ----------

fn input_settings() -> AiSettingsInput {
    serde_json::from_str(
        r#"{"default_provider":null,"context_max_chars":60000,"context_max_turns":10,"providers":[]}"#,
    )
    .unwrap()
}

#[test]
fn my_name_va_ngon_ngu_tra_loi_luu_va_doc_lai() {
    let st = store();
    let mut i = input_settings();
    i.my_name = Some("Mai".into());
    i.reply_lang_mode = Some(ReplyLangMode::Fixed);
    i.reply_lang_fixed = Some("French".into());
    settings::save(&st, &i).unwrap();
    let env = settings::load_chip_env(&st).unwrap();
    assert_eq!(env.my_name.as_deref(), Some("Mai"));
    assert_eq!(env.reply_mode, ReplyLangMode::Fixed);
    assert_eq!(env.reply_fixed.as_deref(), Some("French"));
    // chip dung gia tri do
    let c = chips::save(&st, &input(None, "Me", "I am %my_name%, reply in %reply_lang%.", 0), Some("en")).unwrap();
    st.create_session(&NewSession::new(SID, "Hop", "2026-11-14T10:00:00.000Z", "vi")).unwrap();
    assert_eq!(
        chips::resolve(&st, c.id, SID, Some("en"), true).unwrap().content,
        "I am Mai, reply in French."
    );
    // xoa bang chuoi rong
    let mut j = input_settings();
    j.my_name = Some(String::new());
    j.reply_lang_mode = Some(ReplyLangMode::Ui);
    settings::save(&st, &j).unwrap();
    let env = settings::load_chip_env(&st).unwrap();
    assert_eq!((env.my_name, env.reply_mode), (None, ReplyLangMode::Ui));
}

#[test]
fn my_name_qua_dai_va_ngon_ngu_co_dinh_sai_bi_tu_choi() {
    let st = store();
    let mut i = input_settings();
    i.my_name = Some("a".repeat(41));
    assert_eq!(err(settings::save(&st, &i)), "my_name_length");
    let mut j = input_settings();
    j.reply_lang_fixed = Some("x".repeat(17));
    assert_eq!(err(settings::save(&st, &j)), "reply_lang_invalid");
    let mut k = input_settings();
    k.reply_lang_fixed = Some("bad\u{7}".into());
    assert_eq!(err(settings::save(&st, &k)), "reply_lang_invalid");
    let mut ok = input_settings();
    ok.my_name = Some("a".repeat(40));
    assert!(settings::save(&st, &ok).is_ok());
}

#[test]
fn tuy_chon_ngon_ngu_tra_loi_theo_ui_va_theo_ngon_ngu_dich() {
    let st = store_with_session();
    let c = chips::save(&st, &input(None, "Lang", "Reply in %reply_lang%.", 0), Some("en")).unwrap();
    // mac dinh: ngon ngu dich cua phien (vi)
    assert_eq!(chips::resolve(&st, c.id, SID, Some("en"), true).unwrap().content, "Reply in Vietnamese.");
    let mut i = input_settings();
    i.reply_lang_mode = Some(ReplyLangMode::Ui);
    settings::save(&st, &i).unwrap();
    assert_eq!(
        chips::resolve(&st, c.id, SID, Some("pt-PT"), true).unwrap().content,
        "Reply in Portuguese (Portugal)."
    );
}

// ---------- AC-162.3: khung khong co dong nao thi chan, khong gui ----------

#[test]
fn khung_thoi_gian_trong_bi_chan_chip_khung_0_van_gui() {
    let st = store_with_session();
    let c = chips::save(&st, &input(None, "Now", "Now %recent_minutes%.", 10), Some("en")).unwrap();
    assert!(chips::resolve(&st, c.id, SID, Some("en"), true).is_ok());
    // Phien khong co dong loi noi nao: khung > 0 bi chan voi ma rieng; khung 0 khong bi chan boi quy tac nay.
    let st2 = store();
    st2.create_session(&NewSession::new(SID, "Trong", "2026-11-14T11:00:00.000Z", "vi")).unwrap();
    let c2 = chips::save(&st2, &input(None, "Now", "Now %recent_minutes%.", 10), Some("en")).unwrap();
    assert_eq!(err(chips::resolve(&st2, c2.id, SID, Some("en"), true)), "chip_no_content");
    let all = chips::save(&st2, &input(None, "All", "All.", 0), Some("en")).unwrap();
    assert!(chips::resolve(&st2, all.id, SID, Some("en"), true).is_ok());
}
