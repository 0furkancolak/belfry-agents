use super::*;

fn width_of(columns: &[Column]) -> f32 {
    columns.iter().map(|column| column.width() + GAP).sum::<f32>() - GAP
}

#[test]
fn every_column_is_shown_when_there_is_room() {
    assert_eq!(fit(1400.0), Column::ALL);
}

#[test]
fn a_narrow_list_keeps_the_important_columns_in_screen_order() {
    assert_eq!(fit(330.0), [Column::Agent, Column::Folder, Column::Memory]);
    assert_eq!(fit(0.0), []);
}

#[test]
fn columns_never_need_more_than_the_available_width() {
    for available in (120..1400).step_by(7) {
        let columns = fit(available as f32);
        assert!(!columns.is_empty() && width_of(&columns) <= available as f32, "{available}");
    }
}

#[test]
fn less_important_columns_wait_until_the_path_is_readable() {
    let essential = [Column::Agent, Column::Folder, Column::Memory, Column::Cpu, Column::Tokens];
    let with_activity = width_of(&essential) + GAP + Column::LastActivity.width();
    let room_for_running = GAP + Column::Running.width();
    assert!(!fit(with_activity + room_for_running).contains(&Column::Running));
    assert!(fit(with_activity + room_for_running + 90.0).contains(&Column::Running));
}
