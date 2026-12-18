//! A `ZoneSet` holds every zone, including the command zone that only a Commander game uses.

use vellum_card::ids::{Zone, ZoneSet};

#[test]
fn a_set_of_the_command_zone_contains_it_and_no_other_zone() {
    let set = ZoneSet::of(Zone::Command);
    assert!(set.contains(Zone::Command));
    assert!(!set.contains(Zone::Battlefield));
    assert!(!ZoneSet::BATTLEFIELD.contains(Zone::Command));
}

#[test]
fn every_zone_an_object_can_be_in_is_in_all_and_its_iteration() {
    let all: Vec<Zone> = ZoneSet::ALL.iter().collect();
    assert_eq!(
        all,
        [
            Zone::Library,
            Zone::Hand,
            Zone::Battlefield,
            Zone::Graveyard,
            Zone::Exile,
            Zone::Stack,
            Zone::Command,
        ]
    );
    for zone in all {
        assert_eq!(ZoneSet::of(zone).iter().collect::<Vec<_>>(), [zone]);
    }
}

#[test]
fn no_set_holds_the_places_that_are_not_zones_an_ability_works_in() {
    assert!(ZoneSet::of(Zone::Nowhere).is_empty());
    assert!(ZoneSet::of(Zone::Merged).is_empty());
    assert!(!ZoneSet::ALL.contains(Zone::Nowhere));
    assert!(!ZoneSet::ALL.contains(Zone::Merged));
}
