//! A `ZoneSet` holds every zone, including the command zone that only a Commander game uses.

use vellum_card::ids::{Zone, ZoneSet};

#[test]
fn a_set_of_the_command_zone_contains_it_and_no_other_zone() {
    let set = ZoneSet::of(Zone::Command);
    assert!(set.contains(Zone::Command));
    assert!(!set.contains(Zone::Battlefield));
    assert!(!ZoneSet::BATTLEFIELD.contains(Zone::Command));
}
