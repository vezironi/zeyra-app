//! Yapılan işlemlerin kaydı. Kayıt, dosyaya dokunulmadan önce açılır.
use crate::error::CoreError;
use crate::model::{Category, OpId, ScanItem};
use crate::settings::{set_aside, sibling};
use crate::trash::TrashEntry;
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
    /// Henüz dokunulmadı.
    Pending,
    /// Taşınıyor; uygulama tam burada kapandıysa çöpe bakılır.
    Moving,
    Trashed,
    /// Çöpe taşındı ama çöpte eşi bulunamadı; geri alırken yeniden aranır.
    Unlocated,
    Skipped,
    Failed,
    Restored,
    Purged,
    /// Kalıcı silme yarıda kaldı; içeriğin bir kısmı gitmiş olabilir.
    PurgeFailed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub id: i64,
    pub op: OpId,
    pub path: PathBuf,
    pub bytes: u64,
    pub category: Category,
    pub state: RecordState,
    /// Çöpe taşımanın başladığı an (Unix saniyesi).
    pub moved_at: Option<i64>,
    /// Çöpteki eşi. Linux kimlikleri yeniden kullandığı için yol ve zamanla birlikte anlamlıdır.
    pub trash: Option<TrashEntry>,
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
        use rusqlite::ErrorCode::{DatabaseCorrupt, NotADatabase};
        if matches!(e.sqlite_error_code(), Some(DatabaseCorrupt | NotADatabase)) {
            return Self::HistoryCorrupt;
        }
        Self::Db(e.to_string())
    }
}

const RECORD_COLUMNS: &str =
    "id, op, path, bytes, category, state, reason, moved_at, trash_id, trash_path, trash_time";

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
                     moved_at INTEGER,
                     trash_id BLOB,
                     trash_path BLOB,
                     trash_time INTEGER,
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

    /// Bozuk dosyayı `.bak` olarak ayırıp yenisini açar. İkinci değer: ayrıldı mı?
    pub fn open_or_reset(path: &Path) -> Result<(Self, bool), CoreError> {
        match Self::open(path) {
            Err(CoreError::HistoryCorrupt) => {
                for suffix in ["-wal", "-shm", ""] {
                    let file = sibling(path, suffix);
                    if file.exists() {
                        set_aside(&file)?;
                    }
                }
                Ok((Self::open(path)?, true))
            }
            other => other.map(|h| (h, false)),
        }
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

    pub fn mark_moving(&mut self, record: i64) -> Result<(), CoreError> {
        self.db.execute(
            "UPDATE record SET state = ?2, moved_at = ?3 WHERE id = ?1",
            params![record, to_text(&RecordState::Moving), now()],
        )?;
        Ok(())
    }

    /// Çöpteki bu öğe başka bir kayda ait mi?
    pub fn is_claimed(&self, entry: &TrashEntry, except: i64) -> Result<bool, CoreError> {
        Ok(self.db.query_row(
            "SELECT EXISTS (SELECT 1 FROM record
             WHERE trash_id = ?1 AND trash_path = ?2 AND trash_time = ?3 AND id <> ?4)",
            params![to_blob(&entry.id), to_blob(entry.original_path.as_os_str()), entry.deleted_at, except],
            |r| r.get(0),
        )?)
    }

    /// `trash` verilmezse eskisi korunur.
    pub fn set_state(
        &mut self,
        record: i64,
        state: RecordState,
        trash: Option<&TrashEntry>,
        reason: Option<&str>,
    ) -> Result<(), CoreError> {
        self.db.execute(
            "UPDATE record SET state = ?2, reason = ?3, trash_id = COALESCE(?4, trash_id),
                 trash_path = COALESCE(?5, trash_path), trash_time = COALESCE(?6, trash_time) WHERE id = ?1",
            params![
                record,
                to_text(&state),
                reason,
                trash.map(|t| to_blob(&t.id)),
                trash.map(|t| to_blob(t.original_path.as_os_str())),
                trash.map(|t| t.deleted_at)
            ],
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
             FROM record WHERE state IN (?1, ?2) ORDER BY id"
        ))?;
        let rows = q.query_map([to_text(&RecordState::Pending), to_text(&RecordState::Moving)], |r| {
            let rec = record(r)?;
            Ok((rec.op, r.get(11)?, rec))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }
}

fn record(r: &Row) -> rusqlite::Result<Record> {
    let trash = match (r.get::<_, Option<Vec<u8>>>(8)?, r.get::<_, Option<Vec<u8>>>(9)?, r.get(10)?) {
        (Some(id), Some(path), Some(deleted_at)) => {
            Some(TrashEntry { id: from_blob(id), original_path: from_blob(path).into(), deleted_at })
        }
        _ => None,
    };
    Ok(Record {
        id: r.get(0)?,
        op: r.get(1)?,
        path: from_blob(r.get(2)?).into(),
        bytes: r.get::<_, i64>(3)? as u64,
        category: from_text(4, &r.get::<_, String>(4)?)?,
        state: from_text(5, &r.get::<_, String>(5)?)?,
        reason: r.get(6)?,
        moved_at: r.get(7)?,
        trash,
    })
}

pub fn now() -> i64 {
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
    use crate::safety::Tool;

    fn entry(id: &OsStr) -> TrashEntry {
        TrashEntry { id: id.into(), original_path: id.into(), deleted_at: 5 }
    }

    fn item(path: PathBuf) -> ScanItem {
        ScanItem {
            id: "x".into(),
            category: Category::BrowserCache,
            tool: Tool::Cleanup,
            safety: Safety::Safe,
            label: "x".into(),
            path,
            fingerprint: Fingerprint {
                kind: ItemKind::File,
                bytes: 7,
                apparent: 7,
                files: 1,
                unreadable: 0,
                cloud_only: 0,
                digest: 0,
            },
            group: None,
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
        h.set_state(op.records[1].id, RecordState::Trashed, Some(&entry(names[1].as_os_str())), None)
            .unwrap();
        let back = h.get(op.id).unwrap().unwrap();
        assert_eq!(back.records.iter().map(|r| r.path.clone()).collect::<Vec<_>>(), names);
        assert_eq!(back.records[1].trash, Some(entry(names[1].as_os_str())));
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
    fn set_state_keeps_known_trash_entry() {
        let d = tempfile::tempdir().unwrap();
        let mut h = History::open(&d.path().join("h.db")).unwrap();
        let op = h.begin(&[item("a".into())]).unwrap();
        let r = op.records[0].id;
        h.set_state(r, RecordState::Trashed, Some(&entry("id".as_ref())), None).unwrap();
        h.set_state(r, RecordState::Restored, None, None).unwrap();
        assert_eq!(h.get(op.id).unwrap().unwrap().records[0].trash, Some(entry("id".as_ref())));
    }
}
