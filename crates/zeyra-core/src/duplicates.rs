//! İçeriği aynı olan dosyaları bulur: önce boyut, sonra baş ve son parça, sonra tam özet.
use crate::index::FileRec;
use crate::platform;
use crate::scan::CancelToken;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

const EDGE: u64 = 64 * 1024;

/// En çok yer açacak grup önce. İptalde `None`. `progress`: okunan ve okunacak bayt.
pub fn find(
    files: Vec<FileRec>,
    cancel: &CancelToken,
    progress: &(dyn Fn(u64, u64) + Sync),
) -> Option<Vec<Vec<FileRec>>> {
    let mut by_size: HashMap<u64, Vec<FileRec>> = HashMap::new();
    for f in files.into_iter().filter(|f| f.len > 0) {
        by_size.entry(f.len).or_default().push(f);
    }
    let candidates: Vec<Vec<FileRec>> =
        by_size.into_values().filter(|g| g.len() > 1).map(distinct_files).filter(|g| g.len() > 1).collect();

    // Diski boğmamak için az iş parçacığı; mekanik diskte fazlası yavaşlatır.
    let pool = rayon::ThreadPoolBuilder::new().num_threads(3).build().ok()?;
    let similar = pool.install(|| split(candidates, cancel, &|f| edges(f)))?;

    let total: u64 = similar.iter().flatten().map(|f| f.len).sum();
    let done = AtomicU64::new(0);
    progress(0, total);
    let mut groups = pool.install(|| {
        split(similar, cancel, &|f| {
            let hash = whole(f, cancel);
            progress(done.fetch_add(f.len, Relaxed) + f.len, total);
            hash
        })
    })?;
    progress(total, total);
    for g in &mut groups {
        g.sort_by(|a, b| a.path.cmp(&b.path));
    }
    groups.sort_by_key(|g| (std::cmp::Reverse(g[0].len * (g.len() as u64 - 1)), g[0].path.clone()));
    Some(groups)
}

/// Grupları özete göre böler; okunamayan veya değişmiş dosya dışarıda kalır.
fn split(
    groups: Vec<Vec<FileRec>>,
    cancel: &CancelToken,
    hash: &(dyn Fn(&FileRec) -> io::Result<blake3::Hash> + Sync),
) -> Option<Vec<Vec<FileRec>>> {
    let out: Vec<Vec<FileRec>> = groups
        .into_par_iter()
        .flat_map_iter(|group| {
            let mut by_hash: HashMap<blake3::Hash, Vec<FileRec>> = HashMap::new();
            for f in group {
                if cancel.is_cancelled() {
                    break;
                }
                if let Some(h) = unchanged(&f).then(|| hash(&f).ok()).flatten().filter(|_| unchanged(&f)) {
                    by_hash.entry(h).or_default().push(f);
                }
            }
            by_hash.into_values().filter(|g| g.len() > 1).collect::<Vec<_>>()
        })
        .collect();
    (!cancel.is_cancelled()).then_some(out)
}

/// Dizin eskimiş olabilir; açmadan önce ve okuduktan sonra bakılır. Buluta kaldırılmış
/// dosyayı açmak indirmeyi başlatırdı.
fn unchanged(f: &FileRec) -> bool {
    std::fs::symlink_metadata(&f.path).is_ok_and(|m| {
        m.is_file() && m.len() == f.len && m.modified().ok() == f.modified && !platform::is_cloud_only(&m)
    })
}

/// Aynı dosyaya giden ikinci ad ya da yol kopya değildir: hard link veya iki yere bağlı
/// disk. Kimliği okunamayan dosyanın gerçekten ayrı olduğu bilinemez; dışarıda kalır.
fn distinct_files(group: Vec<FileRec>) -> Vec<FileRec> {
    let mut seen = HashSet::new();
    group
        .into_iter()
        .filter(|f| platform::file_identity(&f.path).is_some_and(|i| seen.insert(i.id)))
        .collect()
}

fn edges(f: &FileRec) -> io::Result<blake3::Hash> {
    let mut file = File::open(&f.path)?;
    let mut h = blake3::Hasher::new();
    io::copy(&mut (&mut file).take(EDGE), &mut h)?;
    if f.len > EDGE {
        file.seek(SeekFrom::Start(f.len - EDGE))?;
        io::copy(&mut file.take(EDGE), &mut h)?;
    }
    Ok(h.finalize())
}

fn whole(f: &FileRec, cancel: &CancelToken) -> io::Result<blake3::Hash> {
    let mut file = File::open(&f.path)?;
    let mut h = blake3::Hasher::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        if cancel.is_cancelled() {
            return Err(io::ErrorKind::Interrupted.into());
        }
        match file.read(&mut buf)? {
            0 => return Ok(h.finalize()),
            n => h.update(&buf[..n]),
        };
    }
}
