use super::*;

fn read(text: &str) -> io::Result<Settings> {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settings.json");
    std::fs::write(&path, text).unwrap();
    Settings::read(&path)
}

#[test]
fn a_missing_file_sets_nothing() {
    let settings = Settings::read(Path::new("/does/not/exist.json")).unwrap();
    assert_eq!(settings, Settings::default());
    assert!(!settings.alerts.notifications);
}

#[test]
fn reads_prices_and_alerts() {
    let settings = read(
        r#"{"currency":"USD","prices_per_million_tokens":{"m":{"input":1,"cached":0.5,"output":2}},
        "alerts":{"idle_minutes":2,"session_tokens":9,"notifications":true}}"#,
    )
    .unwrap();
    assert_eq!(settings.prices_per_million_tokens["m"], Price { input: 1.0, cached: 0.5, output: 2.0 });
    assert_eq!(settings.alerts.idle_after(), Some(Duration::from_secs(120)));
    assert_eq!((settings.alerts.session_tokens, settings.alerts.notifications), (Some(9), true));
}

#[test]
fn rejects_mistakes_instead_of_ignoring_them() {
    for text in [
        "",
        "[1]",
        r#"{"price":1}"#,
        r#"{"prices_per_million_tokens":{"m":{"input":1,"output":2}}}"#,
        r#"{"prices_per_million_tokens":{"m":{"input":-1,"cached":0,"output":2}}}"#,
        r#"{"alerts":{"idle_minutes":0}}"#,
        r#"{"alerts":{"session_tokens":-4}}"#,
        r#"{"currency":"much too long"}"#,
        r#"{"currency":"\u001b"}"#,
    ] {
        assert!(read(text).is_err(), "{text}");
    }
    assert!(read(&" ".repeat(MAX_BYTES as usize + 1)).is_err());
}
