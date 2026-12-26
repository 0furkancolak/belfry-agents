use super::*;
use crate::table::tests::snapshot;

fn matching(filter: &Filter) -> Vec<u32> {
    let snapshot = snapshot();
    let rows = snapshot.rows.iter().filter(|row| filter.matches(row, snapshot.taken_at));
    rows.map(|row| row.agent.pid).collect()
}

#[test]
fn an_empty_filter_matches_everything() {
    let filter = Filter::default();
    assert_eq!((matching(&filter), filter.is_active()), (vec![42, 43], false));
}

#[test]
fn conditions_have_to_match_together() {
    let mut filter = Filter { tool: Some(Tool::Claude), ..Filter::default() };
    assert_eq!(matching(&filter), [42]);
    filter.status = Some(Status::Unknown);
    assert_eq!(matching(&filter), Vec::<u32>::new());
    filter.tool = None;
    assert_eq!(matching(&filter), [43]);
}

#[test]
fn folder_and_text_find_agents() {
    let folder = |path: &str| Filter { folder: Some(path.into()), ..Filter::default() };
    assert_eq!(matching(&folder("/work/app")), [42]);
    assert_eq!(matching(&folder("/work")), Vec::<u32>::new());
    let mut filter = Filter::default();
    filter.set_text("  WORK/a ");
    assert_eq!((matching(&filter), filter.is_active()), (vec![42], true));
}

#[test]
fn a_folder_below_home_is_found_by_its_short_and_its_full_path() {
    let home = std::env::home_dir().unwrap();
    let snapshot = snapshot();
    let mut row = snapshot.rows[0].clone();
    row.agent.folder = Some(home.join("invented"));
    for text in
        [format!("~{}invented", std::path::MAIN_SEPARATOR), home.join("invented").display().to_string()]
    {
        let mut filter = Filter::default();
        filter.set_text(&text);
        assert!(filter.matches(&row, snapshot.taken_at), "{text}");
    }
}
