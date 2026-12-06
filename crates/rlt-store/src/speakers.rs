//! Nhan nguoi noi thanh pham (N-3, spec-n3-nhan-nguoi-noi.md): sua nhan tay, gop nhan, cap tu choi goi y gop,
//! co thong bao nang cap, bo dem cuc bo, va bo giai "nhan hieu luc" DUY NHAT (AC-N3-05.5).
//!
//! Nhan GOC cua Soniox (`caption_lines.speaker_key`) khong bao gio bi sua o day (AC-N3-04.2).
//! Ten nguoi noi la du lieu ca nhan: file nay khong ghi ten vao bat ky log nao.

use crate::error::{Result, StoreError};
use crate::models::*;
use crate::store::Store;
use rusqlite::{params, OptionalExtension};
use std::collections::HashMap;

/// Gia tri khoi tao cua `settings.speaker_labels_default` khi CAI MOI (AC-N3-01.1). Chi doi thanh `true` sau khi
/// `do-nhan-nguoi-noi-ket-qua.md` ghi PASS moi dong CHAN, co chu ky Reviewer va chu da ghi quyet dinh vao status.md.
/// Chua do thi chua bat: HANG DUY NHAT cho moi noi doc gia tri nay.
pub const SPEAKER_LABELS_DEFAULT_ON: bool = false;

/// Tien to nhan do nguoi dung tao ("New speaker"): khong trung nhan so cua Soniox (`1`..`15`).
const MANUAL_LABEL_PREFIX: &str = "m";

/// Bo dem cuc bo cua mot phien (AC-N3-04.8): chi la SO, khong ten, khong noi dung.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpeakerCounters {
    /// So dong co nhan (nhan goc hoac nhan tay).
    pub labeled_lines: i64,
    /// So dong da duoc nguoi dung sua tay.
    pub edited_lines: i64,
    /// So nguoi noi trong phien.
    pub speakers: i64,
    /// So nguoi noi dang bi gop vao nguoi khac.
    pub merged: i64,
}

/// Bo giai "nhan hieu luc" (AC-N3-04.2, AC-N3-05.4, AC-N3-05.5): nhan tay neu co, khong thi nhan goc, roi theo chuoi
/// `merged_into_key` den cuoi. An toan voi vong (khong lap vo han). MOI noi hien thi, xuat, gui di dung bo giai nay.
#[derive(Debug, Clone, Default)]
pub struct SpeakerResolver {
    merged: HashMap<String, String>,
}

impl SpeakerResolver {
    pub fn new(speakers: &[SessionSpeaker]) -> Self {
        let merged = speakers
            .iter()
            .filter_map(|s| s.merged_into_key.clone().map(|to| (s.speaker_key.clone(), to)))
            .collect();
        Self { merged }
    }

    /// Theo chuoi gop tu `key` den cuoi. Gap vong thi dung o khoa da gap (khong bao gio treo).
    pub fn follow(&self, key: &str) -> String {
        let mut cur = key;
        let mut seen: Vec<&str> = vec![cur];
        while let Some(next) = self.merged.get(cur) {
            if seen.contains(&next.as_str()) {
                break;
            }
            seen.push(next);
            cur = next;
        }
        cur.to_string()
    }

    /// Nhan hieu luc cua mot dong: tay > goc, roi theo gop.
    pub fn effective(&self, raw: Option<&str>, manual: Option<&str>) -> Option<String> {
        manual.or(raw).map(|k| self.follow(k))
    }

    pub fn effective_line(&self, line: &CaptionLine) -> Option<String> {
        self.effective(line.speaker_key.as_deref(), line.speaker_key_manual.as_deref())
    }

    /// Chuoi gop xuat phat tu `start` co di qua `target` khong (ke ca `start` = `target`). Dung de bat vong khi gop.
    pub fn reaches(&self, start: &str, target: &str) -> bool {
        let mut cur = start;
        let mut hops = 0;
        loop {
            if cur == target {
                return true;
            }
            match self.merged.get(cur) {
                Some(next) if hops <= self.merged.len() => {
                    cur = next;
                    hops += 1;
                }
                _ => return false,
            }
        }
    }

    /// Co hang nao dang gop khong (de noi goi biet co can giai khong).
    pub fn is_empty(&self) -> bool {
        self.merged.is_empty()
    }
}

/// Mot dong "doan" hay khong tuy tren nhan tay: dong da sua khong bao gio hien dau "doan" (AC-N3-04.5).
pub fn line_is_guess(line: &CaptionLine) -> bool {
    line.speaker_key_manual.is_none() && line.speaker_guess != 0
}

impl Store {
    // ---------------- cong tat va thong bao ----------------

    /// Gia tri khoi tao cho CAI MOI. Goi mot lan khi DB moi (user_version = 0 truoc migration).
    pub(crate) fn seed_speaker_defaults(&self, fresh_install: bool, default_on: bool) -> Result<()> {
        if fresh_install {
            self.conn().execute(
                "UPDATE settings SET speaker_labels_default = ?1, speaker_notice_seen = 1 WHERE settings_id = 1",
                params![default_on as i64],
            )?;
        }
        Ok(())
    }

    /// Da hien thong bao nang cap chua (AC-N3-01.2).
    pub fn speaker_notice_seen(&self) -> Result<bool> {
        Ok(self.conn().query_row(
            "SELECT speaker_notice_seen FROM settings WHERE settings_id = 1",
            [],
            |r| r.get::<_, i64>(0),
        )? != 0)
    }

    pub fn set_speaker_notice_seen(&self, seen: bool) -> Result<()> {
        self.conn().execute(
            "UPDATE settings SET speaker_notice_seen = ?1 WHERE settings_id = 1",
            params![seen as i64],
        )?;
        Ok(())
    }

    /// Co nen hien thong bao nang cap (AC-N3-01.2): chi khi ban phat hanh bat mac dinh (`default_on`), may nay dang TAT
    /// (nguoi dung cu) va chua xem. Voi `default_on = false` luon `false`: tinh nang khong tu bat cho ai.
    pub fn speaker_notice_pending(&self, default_on: bool) -> Result<bool> {
        Ok(default_on && !self.speaker_labels_default()? && !self.speaker_notice_seen()?)
    }

    // ---------------- giai nhan hieu luc ----------------

    pub fn speaker_resolver(&self, session_id: &str) -> Result<SpeakerResolver> {
        Ok(SpeakerResolver::new(&self.list_session_speakers(session_id)?))
    }

    /// Cac dong cua phien voi `speaker_key` DA THAY bang khoa hieu luc (tay > goc, theo chuoi gop). Moi noi doc nhan
    /// (xuat file, dong bo, Hoi AI, bien ban) dung ham nay de cung ra mot ten (AC-N3-05.5).
    pub fn list_caption_lines_effective(&self, session_id: &str) -> Result<Vec<CaptionLine>> {
        let r = self.speaker_resolver(session_id)?;
        let mut lines = self.list_caption_lines(session_id)?;
        for l in &mut lines {
            l.speaker_key = r.effective_line(l);
        }
        Ok(lines)
    }

    /// Nguoi noi cua phien KHONG tinh nguoi da gop vao nguoi khac (dung cho danh sach nguoi tham gia).
    pub fn list_session_speakers_effective(&self, session_id: &str) -> Result<Vec<SessionSpeaker>> {
        Ok(self
            .list_session_speakers(session_id)?
            .into_iter()
            .filter(|x| x.merged_into_key.is_none())
            .collect())
    }

    /// Bien ban `lang` cua phien la "cu" khi nhan nguoi noi da doi SAU lan sua cuoi cua no (AC-N3-08.5). Khong co
    /// bien ban hoac nhan chua doi bao gio thi `false`.
    pub fn minutes_speaker_stale(&self, session_id: &str, lang: &str) -> Result<bool> {
        Ok(self.conn().query_row(
            "SELECT COALESCE((SELECT s.speakers_changed_at > m.updated_at
                                FROM sessions s, session_minutes m
                               WHERE s.session_id = ?1 AND m.session_id = s.session_id AND m.lang = ?2), 0)",
            params![session_id, lang],
            |r| r.get::<_, i64>(0),
        )? != 0)
    }

    // ---------------- sua nhan tay ----------------

    /// Id cua dong nay va cac dong speech LIEN SAU co cung khoa GOC, dung o dong speech dau tien co khoa goc khac
    /// (AC-N3-04.4). Dong gap duoc bo qua. Dong dau tien (`line_id`) luon co mat.
    pub fn following_same_speaker_ids(&self, session_id: &str, line_id: i64) -> Result<Vec<i64>> {
        let lines = self.list_caption_lines(session_id)?;
        let Some(start) = lines.iter().position(|l| l.caption_line_id == line_id) else {
            return Err(StoreError::NotFound("dong bien ban"));
        };
        let raw = lines[start].speaker_key.clone();
        let mut out = vec![line_id];
        for l in &lines[start + 1..] {
            if l.line_type != "speech" {
                continue;
            }
            if l.speaker_key != raw {
                break;
            }
            out.push(l.caption_line_id);
        }
        Ok(out)
    }

    /// Dat (hoac xoa, `None`) nhan tay cho nhieu dong trong MOT transaction. Tra ve gia tri TRUOC DO de hoan tac.
    /// Khoa khong ton tai trong phien: loi `speaker_key_unknown` (trigger) va khong dong nao doi.
    pub fn apply_manual_speakers(
        &self,
        session_id: &str,
        changes: &[(i64, Option<String>)],
    ) -> Result<Vec<(i64, Option<String>)>> {
        let tx = self.conn().unchecked_transaction()?;
        let mut prev = Vec::with_capacity(changes.len());
        for (id, key) in changes {
            let old: Option<Option<String>> = tx
                .query_row(
                    "SELECT speaker_key_manual FROM caption_lines WHERE caption_line_id = ?1 AND session_id = ?2",
                    params![id, session_id],
                    |r| r.get(0),
                )
                .optional()?;
            let Some(old) = old else {
                return Err(StoreError::NotFound("dong bien ban"));
            };
            tx.execute(
                "UPDATE caption_lines SET speaker_key_manual = ?1 WHERE caption_line_id = ?2 AND session_id = ?3",
                params![key, id, session_id],
            )?;
            prev.push((*id, old));
        }
        tx.commit()?;
        Ok(prev)
    }

    /// Tao nguoi noi moi do nguoi dung chon "New speaker" (AC-N3-04.1). Tra ve khoa (`mix:0:m<N>`).
    pub fn create_manual_speaker(&self, session_id: &str) -> Result<String> {
        let speakers = self.list_session_speakers(session_id)?;
        let ordinal = speakers.iter().map(|s| s.ordinal).max().unwrap_or(0) + 1;
        let mut n = speakers
            .iter()
            .filter(|s| s.soniox_label.starts_with(MANUAL_LABEL_PREFIX))
            .count() as i64
            + 1;
        let key = loop {
            let k = format!("mix:0:{MANUAL_LABEL_PREFIX}{n}");
            if !speakers.iter().any(|s| s.speaker_key == k) {
                break k;
            }
            n += 1;
        };
        self.insert_session_speaker(&NewSessionSpeaker {
            session_id: session_id.into(),
            speaker_key: key.clone(),
            stream_tag: "mix".into(),
            stream_epoch: 0,
            soniox_label: format!("{MANUAL_LABEL_PREFIX}{n}"),
            ordinal,
        })?;
        Ok(key)
    }

    // ---------------- gop nhan ----------------

    /// Gop `from` vao `into` (AC-N3-05.1). Tu choi khi tu gop vao chinh no hoac tao vong (AC-N3-05.4); khong doi gi.
    pub fn merge_speaker(&self, session_id: &str, from: &str, into: &str) -> Result<()> {
        if from == into {
            return Err(StoreError::Speaker("speaker_merge_self"));
        }
        let speakers = self.list_session_speakers(session_id)?;
        if !speakers.iter().any(|s| s.speaker_key == from) || !speakers.iter().any(|s| s.speaker_key == into) {
            return Err(StoreError::Speaker("speaker_unknown"));
        }
        // Vong: tu `into` di theo chuoi gop ma gap lai `from` o BAT KY buoc nao thi tao vong.
        if SpeakerResolver::new(&speakers).reaches(into, from) {
            return Err(StoreError::Speaker("speaker_merge_cycle"));
        }
        self.conn().execute(
            "UPDATE session_speakers SET merged_into_key = ?3 WHERE session_id = ?1 AND speaker_key = ?2",
            params![session_id, from, into],
        )?;
        Ok(())
    }

    /// Tach lai (AC-N3-05.2): xoa quan he gop cua `key`; ten va nhan goc khong doi.
    pub fn unmerge_speaker(&self, session_id: &str, key: &str) -> Result<()> {
        let n = self.conn().execute(
            "UPDATE session_speakers SET merged_into_key = NULL WHERE session_id = ?1 AND speaker_key = ?2",
            params![session_id, key],
        )?;
        if n == 0 {
            return Err(StoreError::Speaker("speaker_unknown"));
        }
        Ok(())
    }

    // ---------------- cap tu choi goi y gop ----------------

    fn ordered_pair<'a>(a: &'a str, b: &'a str) -> (&'a str, &'a str) {
        if a <= b {
            (a, b)
        } else {
            (b, a)
        }
    }

    /// Nho cap da bam "No" (AC-N3-05.3); goi lai khong loi.
    pub fn decline_speaker_merge(&self, session_id: &str, a: &str, b: &str) -> Result<()> {
        if a == b {
            return Err(StoreError::Speaker("speaker_merge_self"));
        }
        let (x, y) = Self::ordered_pair(a, b);
        self.conn().execute(
            "INSERT OR IGNORE INTO speaker_merge_declined (session_id, key_a, key_b, created_at)
             VALUES (?1, ?2, ?3, strftime('%Y-%m-%dT%H:%M:%fZ','now'))",
            params![session_id, x, y],
        )?;
        Ok(())
    }

    pub fn is_speaker_merge_declined(&self, session_id: &str, a: &str, b: &str) -> Result<bool> {
        let (x, y) = Self::ordered_pair(a, b);
        Ok(self
            .conn()
            .query_row(
                "SELECT 1 FROM speaker_merge_declined WHERE session_id = ?1 AND key_a = ?2 AND key_b = ?3",
                params![session_id, x, y],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    /// Cap (nhan cu, nhan moi) nen goi y gop (AC-N3-05.3): `nhan moi` co `stream_epoch` lon hon `nhan cu` CUNG luong
    /// (`stream_tag`) va cung `soniox_label` khac; bo cap da bam "No", cap da gop (mot trong hai da bi gop vao cai kia
    /// hoac cung dich) va nhan do nguoi dung tao. Khong tu gop: chi tra danh sach.
    pub fn suggest_speaker_merges(&self, session_id: &str) -> Result<Vec<(String, String)>> {
        let speakers = self.list_session_speakers(session_id)?;
        let res = SpeakerResolver::new(&speakers);
        let mut out = Vec::new();
        for new in &speakers {
            if new.stream_epoch == 0 || new.merged_into_key.is_some() || new.soniox_label.starts_with(MANUAL_LABEL_PREFIX) {
                continue;
            }
            for old in &speakers {
                if old.stream_tag != new.stream_tag
                    || old.stream_epoch >= new.stream_epoch
                    || old.soniox_label.starts_with(MANUAL_LABEL_PREFIX)
                    || res.follow(&old.speaker_key) == res.follow(&new.speaker_key)
                    || self.is_speaker_merge_declined(session_id, &old.speaker_key, &new.speaker_key)?
                {
                    continue;
                }
                out.push((old.speaker_key.clone(), new.speaker_key.clone()));
            }
        }
        Ok(out)
    }

    // ---------------- bo dem cuc bo ----------------

    pub fn speaker_counters(&self, session_id: &str) -> Result<SpeakerCounters> {
        let c = self.conn();
        let one = |sql: &str| -> Result<i64> { Ok(c.query_row(sql, [session_id], |r| r.get(0))?) };
        Ok(SpeakerCounters {
            labeled_lines: one(
                "SELECT count(*) FROM caption_lines WHERE session_id = ?1
                   AND (speaker_key IS NOT NULL OR speaker_key_manual IS NOT NULL)",
            )?,
            edited_lines: one(
                "SELECT count(*) FROM caption_lines WHERE session_id = ?1 AND speaker_key_manual IS NOT NULL",
            )?,
            speakers: one("SELECT count(*) FROM session_speakers WHERE session_id = ?1")?,
            merged: one(
                "SELECT count(*) FROM session_speakers WHERE session_id = ?1 AND merged_into_key IS NOT NULL",
            )?,
        })
    }
}
