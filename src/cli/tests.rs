use super::*;

fn parse_words(line: &str) -> Result<Command, String> {
    parse(line.split_whitespace().map(OsString::from), Mode::Live)
}

#[test]
fn defaults_to_the_live_view() {
    assert_eq!(parse_words(""), Ok(Command::Watch(Options::default())));
}

#[test]
fn reads_every_option() {
    let expected =
        Options { mode: Mode::Once(Report::Agents), interval: Duration::from_secs(5), warn_percent: 80 };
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

fn mode_of(line: &str) -> Result<Mode, String> {
    match parse_words(line)? {
        Command::Watch(options) => Ok(options.mode),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn chooses_the_output() {
    assert_eq!(mode_of("--json"), Ok(Mode::Once(Report::Json)));
    assert_eq!(mode_of("--by-folder --once"), Ok(Mode::Once(Report::Folders)));
    assert_eq!(mode_of("--once --json --once"), Ok(Mode::Once(Report::Json)));
    assert_eq!(mode_of("--gui"), Ok(Mode::Window));
}

#[test]
fn rejects_contradicting_outputs() {
    for line in ["--gui --json", "--gui --once", "--json --by-folder", "--json=x", "--gui=1"] {
        assert!(mode_of(line).is_err(), "{line} should be rejected");
    }
}

#[test]
fn csv_and_usage_are_reports_of_their_own() {
    assert_eq!(mode_of("--csv"), Ok(Mode::Once(Report::Csv)));
    assert_eq!(mode_of("--once --usage"), Ok(Mode::Once(Report::Usage)));
    for line in ["--csv --usage", "--csv --json", "--usage --gui", "--csv=x", "--usage=7"] {
        assert!(mode_of(line).is_err(), "{line} should be rejected");
    }
}

#[test]
fn only_arguments_that_choose_an_output_replace_the_default() {
    let mode_of = |line: &str| match parse(line.split_whitespace().map(OsString::from), Mode::Window) {
        Ok(Command::Watch(options)) => options.mode,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!((mode_of(""), mode_of("--interval 5")), (Mode::Window, Mode::Window));
    assert_eq!(mode_of("--once"), Mode::Once(Report::Agents));
}
