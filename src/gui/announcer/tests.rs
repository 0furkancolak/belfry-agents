use super::*;
use crate::alerts::active;
use crate::settings::AlertSettings;
use crate::table::tests::snapshot;

#[test]
fn an_alert_is_announced_again_only_after_it_was_gone() {
    let alerts = active(&snapshot(), 50, &AlertSettings::default());
    let mut announcer = Announcer::default();
    assert_eq!(announcer.new_ones(&alerts).len(), 1);
    assert_eq!(announcer.new_ones(&alerts).len(), 0);
    assert_eq!(announcer.new_ones(&[]).len(), 0);
    assert_eq!(announcer.new_ones(&alerts).len(), 1);
}
