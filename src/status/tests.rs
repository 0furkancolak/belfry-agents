use super::*;
use crate::table::tests::snapshot;

fn status(turn: Option<Turn>, silent_seconds: u64, cpu_percent: f32) -> Status {
    let snapshot = snapshot();
    let mut row = snapshot.rows[0].clone();
    row.agent.cpu_percent = cpu_percent;
    let session = row.session.as_mut().unwrap();
    session.activity.turn = turn;
    session.last_activity = Some(snapshot.taken_at - Duration::from_secs(silent_seconds));
    Status::of(&row, snapshot.taken_at)
}

#[test]
fn a_finished_turn_waits_at_once() {
    assert_eq!(status(Some(Turn::User), 1, 0.0), Status::Waiting);
    assert_eq!(status(Some(Turn::User), 1, 90.0), Status::Waiting);
}

#[test]
fn an_unfinished_turn_works_while_there_are_signs_of_it() {
    assert_eq!(status(Some(Turn::Agent), 60, 0.0), Status::Working);
    assert_eq!(status(Some(Turn::Agent), 3000, 50.0), Status::Working);
    assert_eq!(status(Some(Turn::Agent), 61, 0.0), Status::Waiting);
    assert_eq!(status(None, 5, 0.0), Status::Working);
}

#[test]
fn a_long_silence_is_idle() {
    assert_eq!(status(Some(Turn::User), 899, 0.0), Status::Waiting);
    assert_eq!(status(Some(Turn::User), 900, 0.0), Status::Idle);
}

#[test]
fn without_a_session_the_status_is_unknown() {
    let snapshot = snapshot();
    assert_eq!(Status::of(&snapshot.rows[1], snapshot.taken_at), Status::Unknown);
}
