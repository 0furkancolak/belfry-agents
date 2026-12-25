use super::*;

#[test]
fn only_the_program_folder_of_a_bundle_counts() {
    for path in ["/Applications/belfry-agents.app/Contents/MacOS/belfry-agents", "x.app/Contents/MacOS/x"] {
        assert!(contains(Path::new(path)), "{path}");
    }
    for path in [
        "/usr/local/bin/belfry-agents",
        "/x.app/belfry-agents",
        "/x.app/Contents/Resources/x",
        "/x/Contents/MacOS/x",
        "/x.app/Contents/MacOS/deeper/x",
        "x",
        "",
    ] {
        assert!(!contains(Path::new(path)), "{path}");
    }
}
