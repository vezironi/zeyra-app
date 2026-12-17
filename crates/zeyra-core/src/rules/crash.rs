use super::children;
use crate::error::CoreError;
use crate::model::{Category, Safety, ScanItem};
use crate::scan::{Rule, ScanContext};

pub struct CrashReports;

impl Rule for CrashReports {
    fn category(&self) -> Category {
        Category::CrashReports
    }
    fn scan(&self, cx: &ScanContext) -> Result<Vec<ScanItem>, CoreError> {
        let mut out = vec![];
        if cfg!(windows) {
            for p in children(&cx.dirs.local_data.join("CrashDumps")) {
                if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("dmp")) {
                    let label = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
                    out.extend(cx.item(Category::CrashReports, Safety::Review, label, &p)?);
                }
            }
        }
        Ok(out)
    }
}
