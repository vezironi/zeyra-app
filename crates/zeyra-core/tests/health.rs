//! Bellek, işlemci ve çok kaynak kullanan programlar.
use zeyra_core::app::App;
use zeyra_core::health::{group, ProgramUse, Sample};
use zeyra_core::trash::FakeTrash;

const MB: u64 = 1 << 20;

fn s(name: &str, memory: u64, cpu: f32) -> Sample {
    Sample { name: name.into(), memory, cpu }
}

#[test]
fn merges_processes_of_one_program() {
    let got = group(
        vec![s("chrome.exe", 100 * MB, 40.0), s("Chrome.exe", 50 * MB, 20.0), s("code", 70 * MB, 4.0)],
        4,
        true,
    );
    assert_eq!(
        got,
        [
            ProgramUse { name: "chrome".into(), memory: 150 * MB, cpu: Some(15.0) },
            ProgramUse { name: "code".into(), memory: 70 * MB, cpu: Some(1.0) },
        ]
    );
}

#[test]
fn cpu_is_capped() {
    let got = group(vec![s("a", 1, 150.0), s("a", 1, 150.0)], 2, true);
    assert_eq!(got[0].cpu, Some(100.0));
}

#[test]
fn first_sample_has_no_cpu() {
    let got = group(vec![s("a", 1, 50.0), s("b", 2, 5.0)], 2, false);
    assert!(got.iter().all(|p| p.cpu.is_none()));
}

#[test]
fn real_system_is_read() {
    let dir = tempfile::tempdir().unwrap();
    let a = App::open(
        dir.path(),
        Box::new(FakeTrash::new(dir.path())),
        Box::new(zeyra_core::safety::SafetyPolicy::for_current_user),
    )
    .unwrap();
    let first = a.health();
    assert!(first.memory_total > 0 && first.memory_used <= first.memory_total);
    assert_eq!(first.cpu, None);
    assert!(!first.programs.is_empty());
    std::thread::sleep(std::time::Duration::from_millis(300));
    let cpu = a.health().cpu.expect("ikinci örnekte işlemci bilinir");
    assert!((0.0..=100.0).contains(&cpu), "{cpu}");
}

#[test]
fn threads_are_not_listed_as_programs() {
    // Linux'ta her iş parçacığı ayrı bir görev gibi görünür; program listesine yalnızca süreçler girer.
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let worker = std::thread::Builder::new().name("zeyrathreadx".into()).spawn(move || rx.recv()).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let a = App::open(
        dir.path(),
        Box::new(FakeTrash::new(dir.path())),
        Box::new(zeyra_core::safety::SafetyPolicy::for_current_user),
    )
    .unwrap();
    let names: Vec<String> = a.health().programs.into_iter().map(|p| p.name).collect();
    drop(tx);
    worker.join().unwrap().ok();
    assert!(!names.iter().any(|n| n == "zeyrathreadx"), "{names:?}");
}
