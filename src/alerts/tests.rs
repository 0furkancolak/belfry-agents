use super::*;
use crate::table::tests::snapshot;

fn kinds(settings: &AlertSettings, warn_percent: u64) -> Vec<AlertKind> {
    active(&snapshot(), warn_percent, settings).iter().map(|alert| alert.kind).collect()
}

#[test]
fn only_memory_is_watched_without_settings() {
    assert_eq!(kinds(&AlertSettings::default(), 50), [AlertKind::Memory]);
    assert_eq!(kinds(&AlertSettings::default(), 51), []);
}

#[test]
fn tokens_alert_from_the_limit_on() {
    let used = snapshot().rows[0].session.as_ref().unwrap().tokens.unwrap().total().sum();
    let limit = |limit| AlertSettings { session_tokens: Some(limit), ..AlertSettings::default() };
    assert_eq!(kinds(&limit(used), 100), [AlertKind::SessionTokens]);
    assert_eq!(kinds(&limit(used + 1), 100), []);
}

#[test]
fn silence_alerts_unless_the_agent_works() {
    let settings = AlertSettings { idle_minutes: Some(20), ..AlertSettings::default() };
    let mut snapshot = snapshot();
    snapshot.rows[0].agent.cpu_percent = 0.0;
    let session = snapshot.rows[0].session.as_mut().unwrap();
    session.last_activity = Some(snapshot.taken_at - Duration::from_secs(1200));
    let alerts = active(&snapshot, 100, &settings);
    assert_eq!(alerts[0].text, "app (42): idle for 20m 00s");
    snapshot.rows[0].agent.cpu_percent = 90.0;
    assert_eq!(active(&snapshot, 100, &settings), []);
}
