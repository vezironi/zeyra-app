//! Güvenlik durumu: ayrıştırma örnek çıktılarla, gerçek okuma yalnızca Windows'ta.
use zeyra_core::security::{parse_linux, parse_windows, Check, Level, SecurityItem};

const GOOD: &str = r#"{"mp":{"RealTimeProtectionEnabled":true,"AntivirusSignatureAge":0},"av":[{"displayName":"Windows Defender","productState":397568}],"fw":[{"Name":"Domain","Enabled":true},{"Name":"Private","Enabled":true},{"Name":"Public","Enabled":true}]}"#;

fn level_of(items: &[SecurityItem], f: impl Fn(&Check) -> bool) -> Level {
    items.iter().find(|i| f(&i.check)).map(|i| i.level).expect("öğe var")
}

#[test]
fn parses_all_good() {
    let items = parse_windows(GOOD, 7).unwrap();
    assert_eq!(items.len(), 5, "Defender'ın Güvenlik Merkezi kaydı ayrıca gösterilmez: {items:?}");
    assert!(items.iter().all(|i| i.level == Level::Good), "{items:?}");
    assert!(items.iter().any(|i| i.check == Check::Firewall { profile: "Public".into(), on: true }));
}

#[test]
fn old_definitions_warn() {
    let j = GOOD.replace(r#""AntivirusSignatureAge":0"#, r#""AntivirusSignatureAge":9"#);
    let items = parse_windows(&j, 7).unwrap();
    assert_eq!(level_of(&items, |c| matches!(c, Check::Definitions { days: 9 })), Level::Warning);
}

#[test]
fn off_is_problem() {
    let j = GOOD
        .replace(r#""RealTimeProtectionEnabled":true"#, r#""RealTimeProtectionEnabled":false"#)
        .replace(r#"{"Name":"Public","Enabled":true}"#, r#"{"Name":"Public","Enabled":false}"#);
    let items = parse_windows(&j, 7).unwrap();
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
    let on = parse_windows(&with(false, 397568), 7).unwrap();
    assert!(on
        .iter()
        .any(|i| i.check == Check::Antivirus { name: "Kaspersky".into(), on: true, up_to_date: true }));
    assert_eq!(av(&on), Level::Good);
    assert_eq!(
        av(&parse_windows(&with(false, 393472), 7).unwrap()),
        Level::Problem,
        "hiçbir koruma açık değil"
    );
    assert_eq!(av(&parse_windows(&with(true, 270336), 7).unwrap()), Level::Warning, "Defender açıkken");
    assert_eq!(av(&parse_windows(&with(false, 397584), 7).unwrap()), Level::Warning, "açık ama eski");
}

#[test]
fn unexpected_json_is_none() {
    assert!(parse_windows("merhaba", 7).is_none());
    assert!(parse_windows("{}", 7).is_none());
    assert!(parse_windows(r#"{"mp":null,"av":null,"fw":null}"#, 7).is_none(), "hiçbir şey okunamadı");
}

#[test]
fn linux_firewall() {
    let ok = parse_linux(Some("active\n"), Some("ENABLED=yes\n"), Some("inactive\n"));
    assert_eq!(ok.len(), 1);
    assert_eq!(ok[0].check, Check::Firewall { profile: "ufw".into(), on: true });
    assert_eq!(ok[0].level, Level::Good);
    let none = parse_linux(Some("inactive"), None, Some("inactive"));
    assert_eq!((none[0].check.clone(), none[0].level), (Check::NoFirewall, Level::Problem));
    assert!(parse_linux(None, None, None).is_empty());
}

/// Ubuntu'da ufw servisi kapatıldıktan sonra da "active" der; asıl ayar ufw.conf'tadır.
#[test]
fn ufw_disabled_in_config_is_off() {
    let off = parse_linux(Some("active"), Some("# yorum\nENABLED=no\n"), Some("inactive"));
    assert_eq!(off[0].check, Check::NoFirewall);
}

/// Başka bir virüs programı açıkken Defender pasif kipe geçer; bu bir sorun değildir.
#[test]
fn passive_defender_is_not_a_problem() {
    let j = r#"{"mp":{"RealTimeProtectionEnabled":false,"AntivirusSignatureAge":3},"av":[{"displayName":"Kaspersky","productState":397568}],"fw":[]}"#;
    let items = parse_windows(j, 7).unwrap();
    assert!(items.iter().all(|i| i.level == Level::Good), "{items:?}");
    assert!(!items.iter().any(|i| matches!(i.check, Check::RealTime { .. } | Check::Definitions { .. })));
}

#[test]
fn unknown_definition_age_is_not_shown() {
    let j = GOOD.replace(r#""AntivirusSignatureAge":0"#, r#""AntivirusSignatureAge":65535"#);
    assert!(!parse_windows(&j, 7).unwrap().iter().any(|i| matches!(i.check, Check::Definitions { .. })));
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

#[cfg(windows)]
#[test]
fn slow_command_is_stopped() {
    let ps = std::env::var("SystemRoot").unwrap() + r"\System32\WindowsPowerShell\v1.0\powershell.exe";
    let start = std::time::Instant::now();
    let mut cmd = std::process::Command::new(ps);
    cmd.args(["-NoProfile", "-Command", "Start-Sleep 20"]);
    assert!(zeyra_core::security::run_with_timeout(&mut cmd, std::time::Duration::from_secs(1)).is_none());
    assert!(start.elapsed().as_secs() < 10);
}

#[test]
fn definitions_threshold_from_settings() {
    let j = GOOD.replace(r#""AntivirusSignatureAge":0"#, r#""AntivirusSignatureAge":5"#);
    let level = |max| level_of(&parse_windows(&j, max).unwrap(), |c| matches!(c, Check::Definitions { .. }));
    assert_eq!(level(3), Level::Warning);
    assert_eq!(level(7), Level::Good);
}

#[test]
fn defender_under_any_name_is_not_a_second_row() {
    for name in ["Microsoft Defender Antivirus", "Windows Defender", "Microsoft Defender"] {
        let json = format!(
            r#"{{"mp":{{"RealTimeProtectionEnabled":true,"AntivirusSignatureAge":0}},"av":[{{"displayName":"{name}","productState":397568}}],"fw":null}}"#
        );
        let items = parse_windows(&json, 7).unwrap();
        assert_eq!(items.len(), 2, "{name}: {items:?}");
    }
}
