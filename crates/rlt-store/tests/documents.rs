//! Thu vien tai lieu AI (ADR-21 muc 3, T-D6): gioi han 5, CASCADE/SET NULL, tai dung theo bam, ghi nguyen tu, quet mo coi,
//! nang cap 15 -> 16 giu du lieu cu.
use rlt_store::*;
use std::path::PathBuf;

const SID: &str = "11111111-1111-4111-8111-111111111111";

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rlt-docs-{tag}-{}-{}", std::process::id(), line!()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn store() -> Store {
    let s = Store::open_in_memory().unwrap();
    s.create_session(&NewSession::new(
        SID,
        "Hop",
        "2026-11-14T10:00:00.000Z",
        "pt-PT",
    ))
    .unwrap();
    s
}

fn conv(s: &Store) -> i64 {
    s.conn().execute("INSERT INTO ai_conversations (session_id, provider, created_at, updated_at) VALUES (?1, 'ollama', 'a', 'a')", [SID]).unwrap();
    s.conn().last_insert_rowid()
}

fn new_doc(name: &str, n: u8) -> NewDocument {
    NewDocument {
        display_name: name.into(),
        format: "pdf".into(),
        content_sha256: sha256_hex(&[n]),
        original_bytes: 1000,
        page_count: Some(3),
        warnings: vec!["tables_flattened".into()],
        converter_version: "1".into(),
    }
}

#[test]
fn them_tai_lieu_ghi_tep_md_va_dong_db_khop_nhau() {
    let dir = tmp("add");
    let files = DocFiles::new(&dir);
    let s = store();
    let d = s
        .add_document(&files, &new_doc("Bao-cao.pdf", 1), "# Xin chao\nnoi dung")
        .unwrap();
    assert_eq!(d.md_path, format!("documents/{:08}.md", d.document_id));
    assert_eq!(d.md_chars, 19);
    assert_eq!(d.est_tokens, 7); // ceil(19/3)
    assert_eq!(d.warnings, ["tables_flattened"]);
    assert!(dir.join(&d.md_path).is_file());
    assert_eq!(files.read_verified(&d).unwrap(), "# Xin chao\nnoi dung");
    // khong con tep .tmp
    let names: Vec<_> = std::fs::read_dir(dir.join("documents"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(names, [format!("{:08}.md", d.document_id)]);
    // cung byte goc: tim lai duoc theo bam
    assert_eq!(
        s.find_document_by_content(&d.content_sha256)
            .unwrap()
            .unwrap()
            .document_id,
        d.document_id
    );
    assert!(s
        .find_document_by_content(&sha256_hex(b"khac"))
        .unwrap()
        .is_none());
}

#[test]
fn them_that_bai_khong_de_lai_dong_hay_tep() {
    let dir = tmp("fail");
    // `documents` la mot TEP nen khong tao duoc thu muc: ghi that bai
    std::fs::write(dir.join("documents"), b"x").unwrap();
    let files = DocFiles::new(&dir);
    let s = store();
    assert!(s.add_document(&files, &new_doc("a.pdf", 1), "x").is_err());
    assert_eq!(s.doc_stats().unwrap().count, 0);
}

#[test]
fn trung_noi_dung_goc_bi_tu_choi_boi_unique() {
    let dir = tmp("dup");
    let files = DocFiles::new(&dir);
    let s = store();
    s.add_document(&files, &new_doc("a.pdf", 1), "a").unwrap();
    assert!(s.add_document(&files, &new_doc("b.pdf", 1), "b").is_err());
    // dong that bai khong de lai tep mo coi trong thu muc
    let n = std::fs::read_dir(dir.join("documents"))
        .map(|r| r.count())
        .unwrap_or(0);
    assert_eq!(n, 1);
}

#[test]
fn gioi_han_nam_tai_lieu_moi_cuoc_hoi_thoai_va_gan_lap_lai_khong_sao() {
    let dir = tmp("limit");
    let files = DocFiles::new(&dir);
    let s = store();
    let c = conv(&s);
    let ids: Vec<i64> = (1..=6)
        .map(|n| {
            s.add_document(&files, &new_doc(&format!("d{n}.pdf"), n), "x")
                .unwrap()
                .document_id
        })
        .collect();
    for id in &ids[..5] {
        s.attach_document(c, *id).unwrap();
    }
    s.attach_document(c, ids[0]).unwrap(); // lap lai khi da du 5: khong loi
    match s.attach_document(c, ids[5]) {
        Err(StoreError::Doc(code)) => assert_eq!(code, "doc_limit_reached"),
        other => panic!("{other:?}"),
    }
    assert_eq!(s.count_attached_documents(c).unwrap(), 5);
    // go roi gan duoc tai lieu thu 6
    assert!(s.detach_document(c, ids[0]).unwrap());
    s.attach_document(c, ids[5]).unwrap();
    // cuoc khac van con cho trong
    let c2 = conv(&s);
    s.attach_document(c2, ids[0]).unwrap();
}

#[test]
fn xoa_cuoc_hoi_thoai_chi_go_gan_xoa_tai_lieu_thi_xoa_dong_va_tep_con_lich_su_giu_ten() {
    let dir = tmp("del");
    let files = DocFiles::new(&dir);
    let s = store();
    let c1 = conv(&s);
    let c2 = conv(&s);
    let d = s
        .add_document(&files, &new_doc("Bao-cao.pdf", 1), "noi dung")
        .unwrap();
    s.attach_document(c1, d.document_id).unwrap();
    s.attach_document(c2, d.document_id).unwrap();
    // mot tin nhan da dung tai lieu
    s.conn()
        .execute(
            "INSERT INTO ai_messages (ai_conversation_id, session_id, role, content, message_status, created_at, completed_at) \
             VALUES (?1, ?2, 'user', 'hoi', 'completed', 'x', 'x')",
            rusqlite::params![c1, SID],
        )
        .unwrap();
    let mid = s.conn().last_insert_rowid();
    s.replace_message_documents(
        mid,
        &[DocUse {
            document_id: Some(d.document_id),
            document_name: "Bao-cao.pdf".into(),
            chars_sent: 8,
            chunks_used: 1,
            chunks_total: 2,
        }],
    )
    .unwrap();

    // xoa cuoc hoi thoai: tai lieu con
    s.conn()
        .execute(
            "DELETE FROM ai_conversations WHERE ai_conversation_id = ?1",
            [c2],
        )
        .unwrap();
    assert!(s.get_document(d.document_id).unwrap().is_some());
    assert!(dir.join(&d.md_path).is_file());

    // xoa tai lieu: dong va tep mat, go khoi 1 cuoc, lich su con ten
    assert_eq!(s.delete_document(&files, d.document_id).unwrap(), Some(1));
    assert!(s.get_document(d.document_id).unwrap().is_none());
    assert!(!dir.join(&d.md_path).exists());
    assert_eq!(s.count_attached_documents(c1).unwrap(), 0);
    let uses = s.list_message_documents(mid).unwrap();
    assert_eq!(uses.len(), 1);
    assert_eq!(uses[0].document_id, None);
    assert_eq!(uses[0].document_name, "Bao-cao.pdf");
    assert_eq!(s.delete_document(&files, d.document_id).unwrap(), None);
}

#[test]
fn tep_bi_sua_tay_hoac_mat_thi_bao_doc_missing() {
    let dir = tmp("missing");
    let files = DocFiles::new(&dir);
    let s = store();
    let d = s.add_document(&files, &new_doc("a.pdf", 1), "goc").unwrap();
    std::fs::write(dir.join(&d.md_path), "da bi sua").unwrap();
    assert!(matches!(
        files.read_verified(&d),
        Err(StoreError::Doc("doc_missing"))
    ));
    std::fs::remove_file(dir.join(&d.md_path)).unwrap();
    assert!(matches!(
        files.read_verified(&d),
        Err(StoreError::Doc("doc_missing"))
    ));
}

#[test]
fn quet_mo_coi_xoa_tmp_va_md_khong_co_dong_db_va_giu_tep_la() {
    let dir = tmp("sweep");
    let files = DocFiles::new(&dir);
    let s = store();
    let d = s.add_document(&files, &new_doc("a.pdf", 1), "x").unwrap();
    let docs = dir.join("documents");
    std::fs::write(docs.join("00000099.md"), "mo coi").unwrap();
    std::fs::write(docs.join("00000098.md.tmp"), "do dang").unwrap();
    std::fs::write(docs.join("ghi-chu.txt"), "cua nguoi dung").unwrap();
    let r = files.sweep_orphans(&s).unwrap();
    assert_eq!(
        r,
        SweepReport {
            tmp_removed: 1,
            orphans_removed: 1
        }
    );
    assert!(docs.join(format!("{:08}.md", d.document_id)).is_file());
    assert!(docs.join("ghi-chu.txt").is_file());
    assert!(!docs.join("00000099.md").exists());
    // thu muc chua ton tai: khong loi
    let empty = DocFiles::new(tmp("sweep-empty"));
    assert_eq!(empty.sweep_orphans(&s).unwrap(), SweepReport::default());
}

#[test]
fn thong_ke_va_ghi_message_documents_thay_the() {
    let dir = tmp("stats");
    let files = DocFiles::new(&dir);
    let s = store();
    assert_eq!(s.doc_stats().unwrap(), DocStats::default());
    s.add_document(&files, &new_doc("a.pdf", 1), "abc").unwrap();
    s.add_document(&files, &new_doc("b.pdf", 2), "defgh")
        .unwrap();
    assert_eq!(
        s.doc_stats().unwrap(),
        DocStats {
            count: 2,
            total_md_chars: 8,
            total_original_bytes: 2000
        }
    );
    // chunks_used > chunks_total bi CHECK chan
    let c = conv(&s);
    s.conn().execute("INSERT INTO ai_messages (ai_conversation_id, session_id, role, content, message_status, created_at, completed_at) VALUES (?1, ?2, 'user', 'q', 'completed', 'x', 'x')", rusqlite::params![c, SID]).unwrap();
    let mid = s.conn().last_insert_rowid();
    assert!(s
        .replace_message_documents(
            mid,
            &[DocUse {
                document_id: None,
                document_name: "x".into(),
                chars_sent: 1,
                chunks_used: 3,
                chunks_total: 2
            }]
        )
        .is_err());
}

#[test]
fn nang_cap_tu_15_len_16_giu_du_lieu_cu_va_them_cot_moi() {
    let dir = tmp("up15");
    let db = dir.join("v15.sqlite");
    {
        let conn = rusqlite::Connection::open(&db).unwrap();
        for (v, body) in migrations(SCHEMA_SQL)
            .unwrap()
            .into_iter()
            .filter(|(v, _)| *v <= 15)
        {
            conn.execute_batch("PRAGMA foreign_keys = OFF; PRAGMA legacy_alter_table = ON;")
                .unwrap();
            conn.execute_batch(&format!("BEGIN;\n{body}\nCOMMIT;"))
                .unwrap_or_else(|e| panic!("migration {v}: {e}"));
        }
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA legacy_alter_table = OFF;")
            .unwrap();
        assert_eq!(
            conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            15
        );
        conn.execute(
            "INSERT INTO sessions (session_id, title, started_at, target_lang, listen_langs, audio_source_mode, created_at, updated_at) \
             VALUES (?1, 'Cu', '2026-11-14T10:00:00.000Z', 'pt-PT', '[\"en\"]', 'mixed', 'x', 'x')",
            [SID],
        )
        .unwrap();
        conn.execute("INSERT INTO ai_conversations (session_id, provider, created_at, updated_at) VALUES (?1, 'ollama', 'a', 'a')", [SID]).unwrap();
        conn.execute("UPDATE ai_provider_settings SET consent_version = '1', consent_accepted_at = 'x' WHERE provider = 'gemini'", []).unwrap();
    }
    let s = Store::open(&db).unwrap();
    assert_eq!(s.user_version().unwrap(), 22);
    let c = s.conn();
    let n = |sql: &str| c.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!(n("SELECT count(*) FROM ai_conversations"), 1);
    assert_eq!(n("SELECT count(*) FROM ai_documents"), 0);
    assert_eq!(n("SELECT ai_doc_context_max_chars FROM settings"), 40000);
    // dong dong y cu con nguyen, dong y tai lieu chua co
    assert_eq!(
        c.query_row(
            "SELECT consent_version FROM ai_provider_settings WHERE provider = 'gemini'",
            [],
            |r| r.get::<_, String>(0)
        )
        .unwrap(),
        "1"
    );
    assert_eq!(
        n("SELECT count(*) FROM ai_provider_settings WHERE doc_consent_version IS NOT NULL"),
        0
    );
    assert_eq!(n("SELECT count(*) FROM pragma_foreign_key_check"), 0);
    // khoa cai dat ngoai mien bi chan
    assert!(c
        .execute("UPDATE settings SET ai_doc_context_max_chars = 100", [])
        .is_err());
    assert!(c
        .execute("UPDATE settings SET ai_doc_context_max_chars = 200001", [])
        .is_err());
    c.execute("UPDATE settings SET ai_doc_context_max_chars = 5000", [])
        .unwrap();
}
