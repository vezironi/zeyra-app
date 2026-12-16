use crate::error::CoreError;
use crate::model::{Category, Safety, ScanItem};
use crate::safety::walk_tree;
use crate::scan::{Rule, ScanContext};
use std::path::{Path, PathBuf};

/// Seçilen klasörlerdeki `node_modules` ve Rust `target` klasörleri.
pub struct ProjectArtifacts;

impl Rule for ProjectArtifacts {
    fn category(&self) -> Category {
        Category::ProjectArtifacts
    }

    fn scan(&self, cx: &ScanContext) -> Result<Vec<ScanItem>, CoreError> {
        let mut found: Vec<PathBuf> = vec![];
        for root in &cx.settings.scan_folders {
            // Okunamayan klasör diğerlerini engellemez.
            let _ = walk_tree(root, &mut |path, meta| {
                if cx.cancel.is_cancelled() || !meta.is_dir() {
                    return false;
                }
                match path.file_name().and_then(|n| n.to_str()) {
                    Some("node_modules") => {
                        if beside(path, "package.json") {
                            found.push(path.to_owned());
                        }
                        // İçindeki paketlerin kendi node_modules'ları ayrı öğe değildir.
                        false
                    }
                    Some("target") if beside(path, "Cargo.toml") && made_by_cargo(path) => {
                        found.push(path.to_owned());
                        false
                    }
                    Some(".git") => false,
                    _ => true,
                }
            });
            cx.check_cancel()?;
        }
        found.sort();
        found.dedup();
        let mut out = vec![];
        for path in found {
            let project = path.parent().and_then(Path::file_name).unwrap_or_default().to_string_lossy();
            let kind = path.file_name().unwrap_or_default().to_string_lossy();
            let label = format!("{project} · {kind}");
            out.extend(cx.item(Category::ProjectArtifacts, Safety::Review, label, &path)?);
        }
        Ok(out)
    }
}

fn beside(path: &Path, file: &str) -> bool {
    path.with_file_name(file).is_file()
}

/// Kullanıcının kendi "target" klasörünü derleme çıktısından ayırır.
fn made_by_cargo(target: &Path) -> bool {
    target.join("CACHEDIR.TAG").is_file() || target.join(".rustc_info.json").is_file()
}
