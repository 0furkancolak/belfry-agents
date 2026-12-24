use super::*;
use crate::table::tests::snapshot;

#[test]
fn aligns_columns() {
    let expected = "\
AGENT   PID   MEMORY    CPU  RUNNING    INPUT   CACHED   OUTPUT  LAST ACTIVITY  SESSION  FOLDER
claude   42  400 MiB  12.3%  16m 40s     1.2k     3.4M       56        30s ago  exact    /work/app
codex    43  400 MiB  12.3%  16m 40s  unknown  unknown  unknown        unknown  unknown  unknown

Total 800 MiB of 1.6 GiB (50.0%)";
    assert_eq!(render(&snapshot(), 90), expected);
}

#[test]
fn says_when_nothing_is_running() {
    let idle = Snapshot { rows: Vec::new(), agent_memory_bytes: 0, ..snapshot() };
    assert_eq!(render(&idle, 90), format!("{}\nTotal 0 MiB of 1.6 GiB (0.0%)", table::NO_AGENTS));
}
