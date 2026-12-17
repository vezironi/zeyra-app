//! Gerçek disklerde Akıllı Bakım'ı ölçer. Yalnızca okur: hiçbir şey taşınmaz, çöp sahtedir.
//! `cargo run --release -p zeyra-core --example care_measure`
use std::time::Instant;
use zeyra_core::app::{disks, App};
use zeyra_core::safety::SafetyPolicy;
use zeyra_core::trash::FakeTrash;

fn main() {
    let tmp = tempfile::tempdir().unwrap();
    let a =
        App::open(tmp.path(), Box::new(FakeTrash::new(tmp.path())), Box::new(SafetyPolicy::for_current_user))
            .unwrap();
    let t = Instant::now();
    let ticket = a.begin_scan();
    a.scan(&ticket, &|_| {}).unwrap();
    println!("temizlik taraması: {:.1} sn", t.elapsed().as_secs_f64());
    let t = Instant::now();
    a.build_index(&disks(), true, &|_| {});
    println!("disk dizini: {:.1} sn", t.elapsed().as_secs_f64());
    let t = Instant::now();
    a.find_duplicates(&|_, _| {}).unwrap();
    println!("kopya araması: {:.1} sn", t.elapsed().as_secs_f64());
    let t = Instant::now();
    let s = a.care_summary();
    println!("özet: {:.1} sn", t.elapsed().as_secs_f64());
    let gb = |b: u64| b as f64 / (1u64 << 30) as f64;
    println!("güvenli: {} öğe, {:.2} GB", s.safe.count, gb(s.safe.bytes));
    println!("incele: {} öğe, {:.2} GB", s.review.count, gb(s.review.bytes));
    if let Some(d) = s.duplicates {
        println!("kopyalar: {} grup, fazladan {:.2} GB", d.count, gb(d.bytes));
    }
    if let Some(l) = s.large {
        println!("büyük (100 MB+): {} dosya, {:.2} GB", l.count, gb(l.bytes));
    }
    println!("yer açılabilir: {:.2} GB", gb(s.freeable_bytes));
    let dup = a.duplicates();
    let extra: u64 =
        dup.groups.iter().map(|g| g.files.iter().map(|f| f.bytes).sum::<u64>() - g.bytes_each).sum();
    println!("Kopyalar ekranı: {} grup, fazladan {:.2} GB", dup.groups.len(), gb(extra));
}
