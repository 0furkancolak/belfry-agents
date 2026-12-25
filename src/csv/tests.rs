use super::*;
use crate::table::tests::snapshot;

#[test]
fn writes_one_line_per_agent_and_leaves_unknown_values_empty() {
    let text = render(&snapshot(), &Settings::default());
    let lines: Vec<&str> = text.split("\r\n").collect();
    assert_eq!(lines.len(), 3);
    assert!(
        lines[1].starts_with("claude,42,working,/work/app,419430400,12.3,1000,false,1200,3400000,56,400206,")
    );
    assert_eq!(lines[2], "codex,43,unknown,,419430400,12.3,1000,,,,,,,,");
    assert!(lines.iter().all(|line| line.matches(',').count() == TITLES.len() - 1));
}

#[test]
fn special_characters_stay_inside_their_cell() {
    assert_eq!(quoted("plain"), "plain");
    assert_eq!(quoted("a,\"b\"\n"), "\"a,\"\"b\"\"\n\"");
    assert_eq!(quoted("=1+1"), "\"'=1+1\"");
}
