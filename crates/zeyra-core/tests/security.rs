//! Güvenlik durumu: ayrıştırma örnek çıktılarla, gerçek okuma yalnızca Windows'ta.
use zeyra_core::security::{parse_linux, parse_windows, Check, Level, SecurityItem};

const GOOD: &str = r#"{"mp":{"RealTimeProtectionEnabled":true,"AntivirusSignatureAge":0},"av":[{"displayName":"Windows Defender","productState":397568}],"fw":[{"Name":"Domain","Enabled":true},{"Name":"Private","Enabled":true},{"Name":"Public","Enabled":true}]}"#;

fn level_of(items: &[SecurityItem], f: impl Fn(&Check) -> bool) -> Level {
    items.iter().find(|i| f(&i.check)).map(|i| i.level).expect("öğe var")
}

#[test]
fn parses_all_good() {
    let items = parse_windows(GOOD).unwrap();
    assert_eq!(items.len(), 5, "Defender'ın Güvenlik Merkezi kaydı ayrıca gösterilmez: {items:?}");
    assert!(items.iter().all(|i| i.level == Level::Good), "{items:?}");
    assert!(items.iter().any(|i| i.check == Check::Firewall { profile: "Public".into(), on: true }));
}

#[test]
fn old_definitions_warn() {
    let j = GOOD.replace(r#""AntivirusSignatureAge":0"#, r#""AntivirusSignatureAge":9"#);
    let items = parse_windows(&j).unwrap();
    assert_eq!(level_of(&items, |c| matches!(c, Check::Definitions { days: 9 })), Level::Warning);
}

#[test]
fn off_is_problem() {
    let j = GOOD
        .replace(r#""RealTimeProtectionEnabled":true"#, r#""RealTimeProtectionEnabled":false"#)
        .replace(r#"{"Name":"Public","Enabled":true}"#, r#"{"Name":"Public","Enabled":false}"#);
    let items = parse_windows(&j).unwrap();
    assert_eq!(level_of(&items, |c| matches!(c, Check::RealTime { on: false })), Level::Problem);
    assert_eq!(level_of(&items, |c| matches!(c, Check::Firewall { on: false, .. })), Level::Problem);
}

#[test]
fn third_party_av_state() {
    let with = |rt: bool, state: u32| {
        format!(
            r#"{{"mp":{{"RealTimeProtectionEnabled":{rt},"AntivirusSignatureAge":0}},"av":[{{"displayName":"Kaspersky","productState":{state}}}],"fw":[]}}"#
        )
    };
    let av = |items: &[SecurityItem]| level_of(items, |c| matches!(c, Check::Antivirus { .. }));
    let on = parse_windows(&with(false, 397568)).unwrap();
    assert!(on
        .iter()
        .any(|i| i.check == Check::Antivirus { name: "Kaspersky".into(), on: true, up_to_date: true }));
    assert_eq!(av(&on), Level::Good);
    assert_eq!(av(&parse_windows(&with(false, 393472)).unwrap()), Level::Problem, "hiçbir koruma açık değil");
    assert_eq!(av(&parse_windows(&with(true, 270336)).unwrap()), Level::Warning, "Defender açıkken");
    assert_eq!(av(&parse_windows(&with(false, 397584)).unwrap()), Level::Warning, "açık ama eski");
}

#[test]
fn unexpected_json_is_none() {
    assert!(parse_windows("merhaba").is_none());
    assert!(parse_windows("{}").is_none());
    assert!(parse_windows(r#"{"mp":null,"av":null,"fw":null}"#).is_none(), "hiçbir şey okunamadı");
}

#[test]
fn linux_firewall() {
    let ok = parse_linux(Some("active\n"), Some("inactive\n"));
    assert_eq!(ok.len(), 1);
    assert_eq!(ok[0].check, Check::Firewall { profile: "ufw".into(), on: true });
    assert_eq!(ok[0].level, Level::Good);
    let none = parse_linux(Some("inactive"), Some("inactive"));
    assert_eq!((none[0].check.clone(), none[0].level), (Check::NoFirewall, Level::Problem));
    assert!(parse_linux(None, None).is_empty());
}

#[cfg(windows)]
#[test]
fn real_windows_reads() {
    let dir = tempfile::tempdir().unwrap();
    let a = zeyra_core::app::App::open(
        dir.path(),
        Box::new(zeyra_core::trash::FakeTrash::new(dir.path())),
        Box::new(zeyra_core::safety::SafetyPolicy::for_current_user),
    )
    .unwrap();
    let s = a.security();
    assert!(s.readable && !s.items.is_empty() && s.can_open, "{s:?}");
}
