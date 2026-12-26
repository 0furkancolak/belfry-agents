use super::*;

#[test]
fn formats_bytes() {
    assert_eq!(bytes(0), "0 MiB");
    assert_eq!(bytes(300 * 1024 * 1024), "300 MiB");
    assert_eq!(bytes(3 * 1024 * 1024 * 1024 / 2), "1.5 GiB");
}

#[test]
fn formats_token_counts() {
    assert_eq!(token_count(999), "999");
    assert_eq!(token_count(1_500), "1.5k");
    assert_eq!(token_count(2_340_000), "2.3M");
}

#[test]
fn formats_durations() {
    let text = |seconds| duration(Duration::from_secs(seconds));
    assert_eq!(text(59), "59s");
    assert_eq!(text(61), "1m 01s");
    assert_eq!(text(2 * HOUR + 5 * MINUTE), "2h 05m");
    assert_eq!(text(3 * DAY + 4 * HOUR), "3d 04h");
}

#[test]
fn future_time_counts_as_now() {
    let now = SystemTime::now();
    assert_eq!(time_ago(now + Duration::from_secs(9), now), "0s ago");
    assert_eq!(time_ago(now - Duration::from_secs(9), now), "9s ago");
}

#[test]
fn shortens_the_home_folder() {
    let home = Some(Path::new("/home/u"));
    let expected = if cfg!(windows) { r"~\app" } else { "~/app" };
    assert_eq!(folder(Path::new("/home/u/app"), home), expected);
    assert_eq!(folder(Path::new("/home/u"), home), "~");
    assert_eq!(folder(Path::new("/home/user2/app"), home), "/home/user2/app");
}

#[test]
fn hides_control_characters_in_folders() {
    assert_eq!(folder(Path::new("/a\u{1b}[2J\nb"), None), "/a?[2J?b");
}
