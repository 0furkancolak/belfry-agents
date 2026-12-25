use super::*;
use crate::table::tests::snapshot;

#[test]
fn aligns_columns() {
    let expected = "\
AGENT   PID   MEMORY    CPU  RUNNING    INPUT   CACHED   OUTPUT  SUBAGENTS  STATUS   LAST ACTIVITY  SESSION  FOLDER
claude   42  400 MiB  12.3%  16m 40s     1.2k     3.4M       56     400.2k  working        30s ago  exact    /work/app
codex    43  400 MiB  12.3%  16m 40s  unknown  unknown  unknown    unknown  unknown        unknown  unknown  unknown

Total 800 MiB of 1.6 GiB (50.0%)";
    assert_eq!(render_agents(&snapshot(), 90), expected);
}

#[test]
fn says_when_nothing_is_running() {
    let idle = Snapshot { rows: Vec::new(), agent_memory_bytes: 0, ..snapshot() };
    assert_eq!(render_agents(&idle, 90), format!("{}\nTotal 0 MiB of 1.6 GiB (0.0%)", table::NO_AGENTS));
}

#[test]
fn shows_one_line_for_each_folder() {
    let expected = "\
AGENTS   MEMORY    CPU    INPUT   CACHED   OUTPUT   KNOWN  FOLDER
     1  400 MiB  12.3%  unknown  unknown  unknown  0 of 1  unknown
     1  400 MiB  12.3%     1.2k     3.4M       56  1 of 1  /work/app

Total 800 MiB of 1.6 GiB (50.0%)";
    assert_eq!(render_folders(&snapshot(), 90), expected);
}

#[test]
fn pads_wide_characters_by_their_screen_width() {
    let lines =
        [vec!["\u{65e5}\u{672c}".to_owned(), "1".to_owned()], vec!["abcd".to_owned(), "2".to_owned()]];
    assert_eq!(align(&lines, &[Side::Left, Side::Right]), ["\u{65e5}\u{672c}  1", "abcd  2"]);
}
