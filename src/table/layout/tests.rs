use super::*;

const GAP: usize = 1;
const WIDTHS: [usize; Column::ALL.len()] = [6, 7, 8, 6, 7, 7, 7, 7, 9, 7, 13, 9, 40];

fn columns_at(available: usize) -> Vec<Column> {
    fit_columns(&WIDTHS, available, GAP).iter().map(|visible| visible.column).collect()
}

#[test]
fn wide_terminal_shows_every_column() {
    assert_eq!(columns_at(200), Column::ALL);
}

#[test]
fn never_uses_more_than_the_available_width() {
    for available in 0..200 {
        let visible = fit_columns(&WIDTHS, available, GAP);
        let used: usize = visible.iter().map(|visible| visible.width + GAP).sum();
        assert!(used <= available + GAP, "{used} columns used of {available}");
        let is_whole = |visible: &VisibleColumn| visible.width >= WIDTHS[visible.index];
        assert!(visible.iter().all(|visible| visible.column == Column::Folder || is_whole(visible)));
    }
}

#[test]
fn hides_the_least_important_columns_first() {
    let expected = [Column::Agent, Column::Pid, Column::Memory, Column::Cpu, Column::Running, Column::Folder];
    assert_eq!(columns_at(55), expected);
    assert!(columns_at(5).is_empty());
}

#[test]
fn marks_shortened_text() {
    assert_eq!(shorten_start("/home/u/app", 11), "/home/u/app");
    assert_eq!(shorten_start("/home/u/app", 5), "\u{2026}/app");
    assert_eq!(shorten_end("Total 1.8 GiB", 13), "Total 1.8 GiB");
    assert_eq!(shorten_end("Total 1.8 GiB", 11), "Total 1.8 \u{2026}");
    assert_eq!(shorten_end("Total 1.8 GiB", 8), "Total \u{2026}");
    assert_eq!(shorten_end("Total", 1), "\u{2026}");
}

#[test]
fn counts_screen_cells_instead_of_characters() {
    assert_eq!(shorten_start("/\u{65e5}\u{672c}", 5), "/\u{65e5}\u{672c}");
    assert_eq!(shorten_start("/\u{65e5}\u{672c}", 4), "\u{2026}\u{672c}");
    assert_eq!(shorten_start("/\u{65e5}\u{672c}", 2), "\u{2026}");
}
