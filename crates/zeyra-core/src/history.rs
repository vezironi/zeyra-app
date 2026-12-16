//! Yapılan işlemlerin kaydı. Kayıt, dosyaya dokunulmadan önce açılır.
use crate::error::CoreError;
use crate::model::{Category, OpId, ScanItem};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum RecordState {
    Pending,
    Trashed,
    Skipped,
    Failed,
    Restored,
    Purged,
    Gone,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub id: i64,
    pub op: OpId,
    pub path: PathBuf,
    pub bytes: u64,
    pub category: Category,
    pub state: RecordState,
    pub trash_id: Option<OsString>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operation {
    pub id: OpId,
    pub started_at: i64,
    pub finished_at: Option<i64>,
    pub records: Vec<Record>,
}

pub struct History {
    db: Connection,
}

impl From<rusqlite::Error> for CoreError {
    fn from(e: rusqlite::Error) -> Self {
        Self::Db(e.to_string())
    }
}

const RECORD_COLUMNS: &str = "id, op, path, bytes, category, state, trash_id, reason";

impl History {
    pub fn open(path: &Path) -> Result<Self, CoreError> {
        let db = Connection::open(path)?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "foreign_keys", true)?;
        let version: i64 = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
        match version {
            0 => db.execute_batch(
                "BEGIN;
                 CREATE TABLE operation (
                     id INTEGER PRIMARY KEY AUTOINCREMENT,
                     started_at INTEGER NOT NULL,
                     finished_at INTEGER);
                 CREATE TABLE record (
                     id INTEGER PRIMARY KEY AUTOINCREMENT,
                     op INTEGER NOT NULL REFERENCES operation(id),
                     path BLOB NOT NULL,
                     bytes INTEGER NOT NULL,
                     category TEXT NOT NULL,
                     state TEXT NOT NULL,
                     trash_id BLOB,
                     reason TEXT);
                 CREATE INDEX record_op ON record(op);
                 PRAGMA user_version = 1;
                 COMMIT;",
            )?,
            1 => {}
            v => return Err(CoreError::Db(format!("unsupported history version {v}"))),
        }
        Ok(Self { db })
    }

    /// Bütün öğeleri `Pending` olarak tek seferde yazar.
    pub fn begin(&mut self, items: &[ScanItem]) -> Result<Operation, CoreError> {
        let tx = self.db.transaction()?;
        tx.execute("INSERT INTO operation (started_at) VALUES (?1)", [now()])?;
        let op = tx.last_insert_rowid();
        for i in items {
            tx.execute(
                "INSERT INTO record (op, path, bytes, category, state) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    op,
                    to_blob(i.path.as_os_str()),
                    i.fingerprint.bytes as i64,
                    to_text(&i.category),
                    to_text(&RecordState::Pending)
                ],
            )?;
        }
        tx.commit()?;
        self.get(op)?.ok_or_else(|| CoreError::Db("operation vanished".into()))
    }

    /// `trash_id` verilmezse eskisi korunur.
    pub fn set_state(
        &mut self,
        record: i64,
        state: RecordState,
        trash_id: Option<&OsStr>,
        reason: Option<&str>,
    ) -> Result<(), CoreError> {
        self.db.execute(
            "UPDATE record SET state = ?2, trash_id = COALESCE(?3, trash_id), reason = ?4 WHERE id = ?1",
            params![record, to_text(&state), trash_id.map(to_blob), reason],
        )?;
        Ok(())
    }

    pub fn finish(&mut self, op: OpId) -> Result<(), CoreError> {
        self.db.execute("UPDATE operation SET finished_at = ?2 WHERE id = ?1", [op, now()])?;
        Ok(())
    }

    pub fn get(&self, op: OpId) -> Result<Option<Operation>, CoreError> {
        let head = self
            .db
            .query_row("SELECT started_at, finished_at FROM operation WHERE id = ?1", [op], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?;
        let Some((started_at, finished_at)) = head else { return Ok(None) };
        let mut q = self
            .db
            .prepare_cached(&format!("SELECT {RECORD_COLUMNS} FROM record WHERE op = ?1 ORDER BY id"))?;
        let records = q.query_map([op], record)?.collect::<Result<_, _>>()?;
        Ok(Some(Operation { id: op, started_at, finished_at, records }))
    }

    /// Yeniden eskiye.
    pub fn list(&self, limit: u32) -> Result<Vec<Operation>, CoreError> {
        let mut q = self.db.prepare_cached("SELECT id FROM operation ORDER BY id DESC LIMIT ?1")?;
        let ids = q.query_map([limit], |r| r.get(0))?.collect::<Result<Vec<OpId>, _>>()?;
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            out.extend(self.get(id)?);
        }
        Ok(out)
    }

    /// Yarıda kalmış kayıtlar: işlem, başlangıç zamanı, kayıt.
    pub fn pending(&self) -> Result<Vec<(OpId, i64, Record)>, CoreError> {
        let mut q = self.db.prepare(&format!(
            "SELECT {RECORD_COLUMNS}, (SELECT started_at FROM operation WHERE id = op)
             FROM record WHERE state = ?1 ORDER BY id"
        ))?;
        let rows = q.query_map([to_text(&RecordState::Pending)], |r| {
            let rec = record(r)?;
            Ok((rec.op, r.get(8)?, rec))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }
}

fn record(r: &Row) -> rusqlite::Result<Record> {
    Ok(Record {
        id: r.get(0)?,
        op: r.get(1)?,
        path: from_blob(r.get(2)?).into(),
        bytes: r.get::<_, i64>(3)? as u64,
        category: from_text(4, &r.get::<_, String>(4)?)?,
        state: from_text(5, &r.get::<_, String>(5)?)?,
        trash_id: r.get::<_, Option<Vec<u8>>>(6)?.map(from_blob),
        reason: r.get(7)?,
    })
}

pub(crate) fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// Birim enum'ları serde adlarıyla saklar (`"browserCache"`).
fn to_text<T: Serialize>(v: &T) -> String {
    match serde_json::to_value(v) {
        Ok(serde_json::Value::String(s)) => s,
        other => unreachable!("not a unit enum: {other:?}"),
    }
}

fn from_text<T: serde::de::DeserializeOwned>(col: usize, s: &str) -> rusqlite::Result<T> {
    serde_json::from_value(s.into())
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(col, rusqlite::types::Type::Text, Box::new(e)))
}

// Yollar metin olmak zorunda değil; ham halleriyle saklanır.
#[cfg(unix)]
fn to_blob(s: &OsStr) -> Vec<u8> {
    std::os::unix::ffi::OsStrExt::as_bytes(s).to_vec()
}
#[cfg(unix)]
fn from_blob(b: Vec<u8>) -> OsString {
    std::os::unix::ffi::OsStringExt::from_vec(b)
}
#[cfg(windows)]
fn to_blob(s: &OsStr) -> Vec<u8> {
    std::os::windows::ffi::OsStrExt::encode_wide(s).flat_map(u16::to_le_bytes).collect()
}
#[cfg(windows)]
fn from_blob(b: Vec<u8>) -> OsString {
    let units: Vec<u16> = b.as_chunks().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
    std::os::windows::ffi::OsStringExt::from_wide(&units)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;

    fn item(path: PathBuf) -> ScanItem {
        ScanItem {
            id: "x".into(),
            category: Category::BrowserCache,
            safety: Safety::Safe,
            label: "x".into(),
            path,
            fingerprint: Fingerprint {
                kind: ItemKind::File,
                bytes: 7,
                apparent: 7,
                files: 1,
                newest_mtime_ns: 0,
            },
            owner: None,
            blocked_by: None,
            reversible: true,
        }
    }

    #[test]
    fn pending_survives_reopen() {
        let d = tempfile::tempdir().unwrap();
        let db = d.path().join("h.db");
        let op = History::open(&db).unwrap().begin(&[item("a".into()), item("b".into())]).unwrap();
        let h = History::open(&db).unwrap();
        let pending = h.pending().unwrap();
        assert_eq!(pending.len(), 2);
        assert_eq!(pending[0].0, op.id);
        assert_eq!(pending[0].1, op.started_at);
        assert_eq!(h.get(op.id).unwrap().unwrap().finished_at, None);
    }

    #[test]
    fn roundtrips_names() {
        let d = tempfile::tempdir().unwrap();
        let mut h = History::open(&d.path().join("h.db")).unwrap();
        let mut names: Vec<PathBuf> = vec!["Çöp ğüşı İ.txt".into()];
        #[cfg(unix)]
        names.push(<OsString as std::os::unix::ffi::OsStringExt>::from_vec(b"a\xff".to_vec()).into());
        #[cfg(windows)]
        names.push(<OsString as std::os::windows::ffi::OsStringExt>::from_wide(&[0x61, 0xD800]).into());
        let op = h.begin(&names.iter().cloned().map(item).collect::<Vec<_>>()).unwrap();
        h.set_state(op.records[1].id, RecordState::Trashed, Some(names[1].as_os_str()), None).unwrap();
        let back = h.get(op.id).unwrap().unwrap();
        assert_eq!(back.records.iter().map(|r| r.path.clone()).collect::<Vec<_>>(), names);
        assert_eq!(back.records[1].trash_id.as_deref(), Some(names[1].as_os_str()));
        assert_eq!(back.records[1].state, RecordState::Trashed);
        assert_eq!((back.records[0].category, back.records[0].bytes), (Category::BrowserCache, 7));
    }

    #[test]
    fn list_is_newest_first_and_limited() {
        let d = tempfile::tempdir().unwrap();
        let mut h = History::open(&d.path().join("h.db")).unwrap();
        let ids: Vec<_> = (0..3).map(|_| h.begin(&[item("a".into())]).unwrap().id).collect();
        h.finish(ids[2]).unwrap();
        let l = h.list(2).unwrap();
        assert_eq!(l.iter().map(|o| o.id).collect::<Vec<_>>(), vec![ids[2], ids[1]]);
        assert!(l[0].finished_at.is_some());
    }

    #[test]
    fn set_state_keeps_known_trash_id() {
        let d = tempfile::tempdir().unwrap();
        let mut h = History::open(&d.path().join("h.db")).unwrap();
        let op = h.begin(&[item("a".into())]).unwrap();
        let r = op.records[0].id;
        h.set_state(r, RecordState::Trashed, Some("id".as_ref()), None).unwrap();
        h.set_state(r, RecordState::Restored, None, None).unwrap();
        assert_eq!(h.get(op.id).unwrap().unwrap().records[0].trash_id, Some("id".into()));
    }
}
