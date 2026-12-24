use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

use tempfile::TempDir;

use super::*;

const SMALL_LIMIT: u64 = 8;

struct Fixture {
    _folder: TempDir,
    path: PathBuf,
    tail: Tail,
}

impl Fixture {
    fn new(content: &str) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("log.jsonl");
        std::fs::write(&path, content).unwrap();
        Self { _folder: folder, path, tail: Tail::new() }
    }

    fn append(&self, text: &str) {
        OpenOptions::new().append(true).open(&self.path).unwrap().write_all(text.as_bytes()).unwrap();
    }

    fn read(&mut self) -> Vec<String> {
        let mut lines = Vec::new();
        let mut file = File::open(&self.path).unwrap();
        let collect = |line: &[u8]| {
            lines.push(String::from_utf8_lossy(line).trim_end().to_owned());
            ControlFlow::Continue(())
        };
        self.tail.read_with_limit(&mut file, SMALL_LIMIT, collect).unwrap();
        lines
    }

    fn is_outdated(&self) -> bool {
        self.tail.is_outdated(&mut File::open(&self.path).unwrap()).unwrap()
    }
}

#[test]
fn returns_each_line_once() {
    let mut log = Fixture::new("one\ntwo\n");
    assert_eq!(log.read(), ["one", "two"]);
    assert!(log.read().is_empty());
    log.append("three\n");
    assert_eq!(log.read(), ["three"]);
}

#[test]
fn waits_for_the_end_of_an_unfinished_line() {
    let mut log = Fixture::new("one\ntw");
    assert_eq!(log.read(), ["one"]);
    assert!(log.read().is_empty());
    log.append("o\n");
    assert_eq!(log.read(), ["two"]);
}

#[test]
fn skips_a_line_over_the_limit() {
    let mut log = Fixture::new("one\nthis line is much too long\ntwo\n");
    assert_eq!(log.read(), ["one", "two"]);
}

#[test]
fn skips_an_oversized_line_that_arrives_in_pieces() {
    let mut log = Fixture::new("far too long");
    assert!(log.read().is_empty());
    log.append(" and more");
    assert!(log.read().is_empty());
    log.append(" end\nnext\n");
    assert_eq!(log.read(), ["next"]);
}

#[test]
fn line_of_exactly_the_limit_is_kept() {
    let mut log = Fixture::new("1234567\n12345678\nend\n");
    assert_eq!(log.read(), ["1234567", "end"]);
}

#[test]
fn stops_when_asked_and_continues_from_there() {
    let mut log = Fixture::new("one\ntwo\n");
    let mut file = File::open(&log.path).unwrap();
    log.tail.read_new_lines(&mut file, |_| ControlFlow::Break(())).unwrap();
    assert_eq!(log.read(), ["two"]);
}

#[test]
fn notices_a_shortened_or_swapped_file() {
    let mut log = Fixture::new("one\ntwo\n");
    log.read();
    assert!(!log.is_outdated());
    std::fs::write(&log.path, "one\n").unwrap();
    assert!(log.is_outdated());

    let mut log = Fixture::new("one\n");
    log.read();
    let replacement = log.path.with_extension("new");
    std::fs::write(&replacement, "other and longer\n").unwrap();
    std::fs::rename(&replacement, &log.path).unwrap();
    assert!(log.is_outdated());
}

#[test]
fn refuses_to_open_a_folder_or_missing_file() {
    let folder = tempfile::tempdir().unwrap();
    assert!(open_regular(folder.path()).is_err());
    assert!(open_regular(&folder.path().join("missing")).is_err());
}

#[test]
fn notices_content_rewritten_in_place() {
    for replacement in ["ONE\nTWO\n", "ONE\nTWO\nthree\n"] {
        let mut log = Fixture::new("one\ntwo\n");
        log.read();
        std::fs::write(&log.path, replacement).unwrap();
        assert!(log.is_outdated(), "{replacement:?}");
    }
}

#[test]
fn appended_lines_are_not_a_rewrite() {
    let mut log = Fixture::new("one\ntw");
    log.read();
    log.append("o\nthree\n");
    assert!(!log.is_outdated());
}
