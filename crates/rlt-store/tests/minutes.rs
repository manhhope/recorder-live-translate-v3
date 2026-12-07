//! N-2 (V22): kho bien ban. AC-120.1 luu va mo lai, AC-120.2 ban AI goc bat bien, AC-120.3 dung mot ban truoc,
//! AC-120.4 xoa theo phien, AC-127.7 nang cap tu V21 khong lam hong du lieu cu.
use rlt_store::*;

const SID: &str = "11111111-1111-4111-8111-111111111111";
const SID2: &str = "22222222-2222-4222-8222-222222222222";

fn store() -> Store {
    let s = Store::open_in_memory().unwrap();
    for id in [SID, SID2] {
        s.create_session(&NewSession::new(
            id,
            "Hop",
            "2026-12-01T10:00:00.000Z",
            "pt-PT",
        ))
        .unwrap();
        s.finish_session(id, "stopped", "2026-12-01T11:00:00.000Z", 3_600_000)
            .unwrap();
    }
    s
}

#[test]
fn luu_va_mo_lai_dung_ban_da_luu() {
    let s = store();
    assert!(s.get_minutes(SID, "en").unwrap().is_none());
    s.put_minutes_draft(
        SID,
        "en",
        r#"{"a":1}"#,
        Some(r#"{"a":1}"#),
        Some("claude_cli"),
    )
    .unwrap();
    let r = s.get_minutes(SID, "en").unwrap().unwrap();
    assert_eq!(r.doc_json, r#"{"a":1}"#);
    assert_eq!(r.ai_json.as_deref(), Some(r#"{"a":1}"#));
    assert_eq!(r.prev_json, None);
    assert_eq!(r.provider.as_deref(), Some("claude_cli"));
    assert!(
        s.get_minutes(SID, "pt-PT").unwrap().is_none(),
        "moi ngon ngu mot ban rieng"
    );
    assert_eq!(s.list_minutes_langs(SID).unwrap(), vec!["en".to_string()]);
    assert_eq!(s.sessions_with_minutes().unwrap(), vec![SID.to_string()]);
}

#[test]
fn tu_luu_khong_dong_toi_ban_ai_goc_va_ban_truoc() {
    let s = store();
    s.put_minutes_draft(SID, "en", "ai0", Some("ai0"), Some("p"))
        .unwrap();
    for i in 0..10 {
        assert!(s.save_minutes(SID, "en", &format!("edit{i}")).unwrap());
    }
    let r = s.get_minutes(SID, "en").unwrap().unwrap();
    assert_eq!(r.doc_json, "edit9");
    assert_eq!(
        r.ai_json.as_deref(),
        Some("ai0"),
        "ban AI goc phai nguyen tung byte"
    );
    assert_eq!(r.prev_json, None);
    assert!(
        !s.save_minutes(SID, "pt-PT", "x").unwrap(),
        "chua co ban thi khong tao ngam"
    );
}

#[test]
fn tao_lai_giu_dung_mot_ban_truoc() {
    let s = store();
    s.put_minutes_draft(SID, "en", "ai0", Some("ai0"), Some("p"))
        .unwrap();
    s.save_minutes(SID, "en", "edit-a").unwrap();
    s.put_minutes_draft(SID, "en", "ai1", Some("ai1"), Some("p2"))
        .unwrap();
    let r = s.get_minutes(SID, "en").unwrap().unwrap();
    assert_eq!(
        (
            r.doc_json.as_str(),
            r.ai_json.as_deref(),
            r.prev_json.as_deref()
        ),
        ("ai1", Some("ai1"), Some("edit-a"))
    );
    s.save_minutes(SID, "en", "edit-b").unwrap();
    s.put_minutes_draft(SID, "en", "ai2", Some("ai2"), Some("p"))
        .unwrap();
    let r = s.get_minutes(SID, "en").unwrap().unwrap();
    assert_eq!(
        r.prev_json.as_deref(),
        Some("edit-b"),
        "chi MOT ban truoc: ban cu hon bi bo"
    );
}

#[test]
fn repor_ban_ai_giu_ban_dang_sua_thanh_ban_truoc_va_doi_cho_duoc() {
    let s = store();
    s.put_minutes_draft(SID, "en", "ai0", Some("ai0"), Some("p"))
        .unwrap();
    s.save_minutes(SID, "en", "edit").unwrap();
    assert_eq!(
        s.restore_minutes_ai(SID, "en").unwrap().as_deref(),
        Some("ai0")
    );
    let r = s.get_minutes(SID, "en").unwrap().unwrap();
    assert_eq!(
        (r.doc_json.as_str(), r.prev_json.as_deref()),
        ("ai0", Some("edit"))
    );
    assert_eq!(
        s.restore_minutes_prev(SID, "en").unwrap().as_deref(),
        Some("edit")
    );
    assert_eq!(
        s.restore_minutes_prev(SID, "en").unwrap().as_deref(),
        Some("ai0"),
        "bam hai lan thi quay lai"
    );
    assert_eq!(s.restore_minutes_ai(SID, "pt-PT").unwrap(), None);
}

#[test]
fn soan_tay_khong_co_ban_ai_goc() {
    let s = store();
    s.put_minutes_draft(SID, "en", "blank", None, None).unwrap();
    s.save_minutes(SID, "en", "typed").unwrap();
    assert_eq!(
        s.restore_minutes_ai(SID, "en").unwrap(),
        None,
        "khong co ban AI de dua ve"
    );
    assert_eq!(s.get_minutes(SID, "en").unwrap().unwrap().doc_json, "typed");
}

#[test]
fn xoa_phien_xoa_het_bien_ban() {
    let s = store();
    s.put_minutes_draft(SID, "en", "a", Some("a"), Some("p"))
        .unwrap();
    s.put_minutes_draft(SID, "pt-PT", "b", Some("b"), Some("p"))
        .unwrap();
    s.put_minutes_draft(SID2, "en", "c", Some("c"), Some("p"))
        .unwrap();
    assert!(s.delete_session(SID).unwrap());
    let n: i64 = s
        .conn()
        .query_row(
            "SELECT count(*) FROM session_minutes WHERE session_id = ?1",
            [SID],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(n, 0, "khong con dong nao cua phien da xoa (AC-120.4)");
    assert!(
        s.get_minutes(SID2, "en").unwrap().is_some(),
        "phien khac con nguyen"
    );
}

#[test]
fn ngon_ngu_la_la_bi_tu_choi_boi_check() {
    let s = store();
    assert!(s.put_minutes_draft(SID, "fr", "a", None, None).is_err());
}

#[test]
fn debug_che_noi_dung() {
    let s = store();
    s.put_minutes_draft(SID, "en", "BI-MAT-CUA-KHACH", Some("x"), Some("p"))
        .unwrap();
    let r = s.get_minutes(SID, "en").unwrap().unwrap();
    assert!(!format!("{r:?}").contains("BI-MAT"));
}
