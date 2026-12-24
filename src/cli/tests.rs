use super::*;

fn parse_words(line: &str) -> Result<Command, String> {
    parse(line.split_whitespace().map(OsString::from))
}

#[test]
fn defaults_to_the_live_view() {
    assert_eq!(parse_words(""), Ok(Command::Watch(Options::default())));
}

#[test]
fn reads_every_option() {
    let expected = Options { mode: Mode::Once, interval: Duration::from_secs(5), warn_percent: 80 };
    assert_eq!(parse_words("--once --interval 5 --warn-percent 80"), Ok(Command::Watch(expected)));
}

#[test]
fn help_and_version_win() {
    assert_eq!(parse_words("--once --help"), Ok(Command::Help));
    assert_eq!(parse_words("-V"), Ok(Command::Version));
}

#[test]
fn rejects_bad_input() {
    for line in [
        "--unknown",
        "extra",
        "--interval",
        "--interval 0",
        "--interval 3601",
        "--interval soon",
        "--warn-percent 0",
        "--warn-percent 101",
        "--warn-percent -5",
    ] {
        assert!(parse_words(line).is_err(), "{line} should be rejected");
    }
}

#[test]
fn accepts_values_after_an_equals_sign() {
    let expected = Options { interval: Duration::from_secs(3), warn_percent: 80, ..Options::default() };
    assert_eq!(parse_words("--interval=3 --warn-percent=80"), Ok(Command::Watch(expected)));
}

#[test]
fn rejects_bad_values_after_an_equals_sign() {
    for line in
        ["--interval=", "--interval=0", "--interval= 3", "--interval=3=4", "--once=yes", "--help=me", "=3"]
    {
        assert!(parse_words(line).is_err(), "{line} should be rejected");
    }
}
