use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, TS)]
#[serde(tag = "kind", content = "detail", rename_all = "camelCase")]
#[ts(export)]
pub enum CoreError {
    #[error("scan is no longer valid")]
    ScanExpired,
    #[error("recycle bin quota exceeded on {volume}")]
    QuotaExceeded {
        volume: String,
        #[ts(type = "number")]
        needed: u64,
        #[ts(type = "number")]
        free: u64,
    },
    #[error("trash cannot be read")]
    TrashUnreadable,
    #[error("this place is protected")]
    NotAllowed,
    #[error("contains files that exist only in the cloud")]
    CloudOnly,
    #[error("part of this folder cannot be read")]
    PartlyUnreadable,
    #[error("{0} is an essential system package")]
    Blocked(String),
    /// Başka bir kaldırıcı açık; adı.
    #[error("the uninstaller of {0} is still running")]
    Busy(String),
    #[error("the item changed since it was listed")]
    ItemChanged,
    #[error("cancelled")]
    Cancelled,
    #[error("history file is damaged")]
    HistoryCorrupt,
    #[error("database: {0}")]
    Db(String),
    #[error("io: {0}")]
    Io(String),
}

impl From<std::io::Error> for CoreError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e.to_string())
    }
}
