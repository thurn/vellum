//! A train witness is a check the hub requires because a landing in the train displaced a
//! catch of it. A later commit in the same train can rename or delete that check.

use super::*;
use ignite_core::tipround::shared::train::Evidence;

/// The evidence this machine reported for the generation `pin`.
fn evidence(fleet: &Fleet, pin: &Pin) -> Evidence {
    journal::evidence(&fleet.db.lock().unwrap(), pin)
        .unwrap()
        .into_iter()
        .find(|e| e.platform == Os::Linux)
        .unwrap()
}

/// A train whose one landing displaced a catch of `unit:old`, at a head that lists only
/// `unit:new`.
fn generation() -> (Fleet, Pin) {
    let fleet = Fleet::new();
    candidate_round::accept_catches(
        &fleet.db.lock().unwrap(),
        &commit(CUT),
        &[name("unit:old")],
        ignite_core::time::Timestamp::EPOCH,
    )
    .unwrap();
    assert_eq!(
        fleet.local().next_target(&fleet.linux).unwrap(),
        Some(commit(CUT))
    );
    let pin = fleet.active().pin;
    fleet
        .world
        .work
        .set_checks(&pin.head, vec![check("new", 'a')]);
    (fleet, pin)
}

#[test]
fn a_witness_the_complete_listing_no_longer_names_is_dropped_and_recorded() {
    let (fleet, pin) = generation();
    fleet
        .world
        .work
        .dropped_witnesses
        .lock()
        .unwrap()
        .push(name("unit:old"));
    assert_eq!(
        fleet.local().verify(&fleet.linux, &pin.head).unwrap(),
        TipOutcome::TrainChecked
    );
    let local = evidence(&fleet, &pin);
    assert!(local.listing_complete);
    assert_eq!(local.dropped_witnesses, [name("unit:old")]);
    assert_eq!(local.passed.len(), 1);
}

#[test]
fn a_witness_whose_family_failed_to_list_still_waits_and_is_reported_a_round_later() {
    let (fleet, pin) = generation();
    fleet.world.work.unlisted.lock().unwrap().insert(
        pin.head.clone(),
        vec![Unlisted {
            name: name("unit:old"),
            family: "unit".into(),
            message: "the train listing did not include required witness unit:old".into(),
            reportable: false,
            platforms: Vec::new(),
        }],
    );
    let reported = || {
        fleet
            .world
            .hub
            .incomplete_reports()
            .into_iter()
            .filter(|report| report.check == name("unit:old"))
            .count()
    };
    let mut local = fleet.local();
    for (round, expected) in [(1, 0), (2, 1), (3, 1)] {
        let outcome = local.verify(&fleet.linux, &pin.head).unwrap();
        assert!(
            matches!(&outcome, TipOutcome::Waiting { checks, .. } if checks.contains(&name("unit:old"))),
            "round {round}: {outcome:?}"
        );
        assert!(!evidence(&fleet, &pin).listing_complete);
        assert_eq!(reported(), expected, "round {round}");
    }
    assert_eq!(fleet.active().phase, Phase::Verifying);
}
