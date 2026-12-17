use crate::error::CoreError;
use crate::model::{Category, Safety, ScanItem};
use crate::scan::{Rule, ScanContext};

/// Windows'ta Explorer bu dosyaları kilitli tuttuğu için yalnızca Linux.
pub struct Thumbnails;

impl Rule for Thumbnails {
    fn category(&self) -> Category {
        Category::Thumbnails
    }
    fn scan(&self, cx: &ScanContext) -> Result<Vec<ScanItem>, CoreError> {
        if !cfg!(target_os = "linux") {
            return Ok(vec![]);
        }
        let dir = cx.dirs.cache.join("thumbnails");
        Ok(cx.item(Category::Thumbnails, Safety::Safe, "thumbnails", &dir)?.into_iter().collect())
    }
}
