use super::children;
use crate::error::CoreError;
use crate::model::{Category, Safety, ScanItem};
use crate::platform;
use crate::safety::walk_tree;
use crate::scan::{Rule, ScanContext};
use std::path::Path;
use std::time::{Duration, SystemTime};

const MIN_AGE: Duration = Duration::from_secs(7 * 86_400);

/// Geçici klasörün doğrudan altındaki, yedi gündür hiç dokunulmamış öğeler.
pub struct Temp;

impl Rule for Temp {
    fn category(&self) -> Category {
        Category::Temp
    }

    fn scan(&self, cx: &ScanContext) -> Result<Vec<ScanItem>, CoreError> {
        let Some(dir) = &cx.dirs.temp else { return Ok(vec![]) };
        let open = platform::open_paths();
        let mut out = vec![];
        for path in children(dir) {
            cx.check_cancel()?;
            let mine = path.symlink_metadata().is_ok_and(|m| platform::owned_by_me(&m));
            if mine && !open.iter().any(|o| o.starts_with(&path)) && is_old(&path, cx) {
                let label = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                out.extend(cx.item(Category::Temp, Safety::Review, label, &path)?);
            }
        }
        Ok(out)
    }
}

/// Ağaçtaki her şeyin oluşturma ve değişiklik tarihi yeterince eski mi?
/// Okunamayan bir şey varsa emin olunamaz; eski sayılmaz.
fn is_old(path: &Path, cx: &ScanContext) -> bool {
    let mut old = true;
    let unreadable = walk_tree(path, &mut |_, meta| {
        let aged = |t: SystemTime| cx.now.duration_since(t).is_ok_and(|age| age >= MIN_AGE);
        // Oluşturma tarihi her dosya sisteminde yoktur.
        old &= meta.modified().is_ok_and(aged) && meta.created().map_or(true, aged);
        old && !cx.cancel.is_cancelled()
    });
    old && matches!(unreadable, Ok(0))
}
