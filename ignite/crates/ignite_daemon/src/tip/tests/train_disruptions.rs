//! A release train meets disruptions while it verifies one generation: a listing that drops or
//! re-hashes a check that already passed, a check switched off, a failed check that leaves the
//! listing, the hub losing a platform's evidence, a daemon restart and a hub that cannot be
//! reached while a search renews its lease. Release train 1 met all of these on 2026-12-15 with
//! no test for any. Each test drives the generation through one of them.

use super::*;

fn setup() -> Fleet {
    let fleet = Fleet::new();
    assert_eq!(
        fleet.local().next_target(&fleet.linux).unwrap(),
        Some(commit(CUT))
    );
    fleet
}

fn phase(fleet: &Fleet) -> Phase {
    fleet.active().phase
}

/// Both canonical hosts verify the generation's head, as they do in rounds.
fn both_hosts(fleet: &Fleet, tip: &Commit) -> (TipOutcome, TipOutcome) {
    let local = fleet.local().verify(&fleet.linux, tip).unwrap();
    let peer = fleet.peer().verify(&fleet.windows, tip).unwrap();
    (local, peer)
}

#[test]
fn a_required_check_that_leaves_the_listing_after_it_passed_does_not_stop_the_train() {
    let fleet = setup();
    let world = &fleet.world;
    let pin = fleet.active().pin;
    let tip = &pin.head;
    let (mut a, b) = (check("a", 'a'), check("b", 'b'));
    a.reuse = false;
    world.work.set_checks(tip, vec![a.clone(), b.clone()]);
    world.work.set_outcome(tip, &b.check, Outcome::Incomplete);
    assert!(matches!(
        fleet.local().verify(&fleet.linux, tip).unwrap(),
        TipOutcome::Waiting { .. }
    ));

    world.work.set_checks(tip, vec![b.clone()]);
    world.work.set_outcome(tip, &b.check, Outcome::Pass);
    let (local, peer) = both_hosts(&fleet, tip);

    assert_eq!(local, TipOutcome::TrainChecked, "{local:?}");
    assert_eq!(peer, TipOutcome::TrainChecked, "{peer:?}");
    assert_eq!(phase(&fleet), Phase::Promoting);
}

/// Verifies once with `b` incomplete, so `a` has passed and the generation still waits.
fn first_round(fleet: &Fleet, a: &TipCheck, b: &TipCheck) -> Pin {
    let world = &fleet.world;
    let pin = fleet.active().pin;
    world.work.set_checks(&pin.head, vec![a.clone(), b.clone()]);
    world
        .work
        .set_outcome(&pin.head, &b.check, Outcome::Incomplete);
    let outcome = fleet.local().verify(&fleet.linux, &pin.head).unwrap();
    assert!(matches!(outcome, TipOutcome::Waiting { .. }), "{outcome:?}");
    pin
}

fn pair() -> (TipCheck, TipCheck) {
    let mut a = check("a", 'a');
    a.reuse = false;
    (a, check("b", 'b'))
}

#[test]
fn a_key_whose_input_hash_changes_after_it_passed_is_run_again_under_the_new_hash() {
    let fleet = setup();
    let (a, b) = pair();
    let pin = first_round(&fleet, &a, &b);
    let tip = &pin.head;
    let rehashed = check("a", 'c');
    fleet
        .world
        .work
        .set_checks(tip, vec![rehashed.clone(), b.clone()]);
    fleet.world.work.set_outcome(tip, &b.check, Outcome::Pass);
    let (local, peer) = both_hosts(&fleet, tip);
    assert_eq!(local, TipOutcome::TrainChecked, "{local:?}");
    assert_eq!(peer, TipOutcome::TrainChecked, "{peer:?}");
    assert_eq!(fleet.active().pin, pin);
    assert_eq!(phase(&fleet), Phase::Promoting);
}

#[test]
fn a_check_switched_off_mid_train_does_not_stop_the_train() {
    let fleet = setup();
    let (a, b) = pair();
    let pin = first_round(&fleet, &a, &b);
    let tip = &pin.head;
    fleet.world.work.switch_off(tip, &a.check);
    fleet.world.work.set_outcome(tip, &b.check, Outcome::Pass);
    let (local, peer) = both_hosts(&fleet, tip);
    assert_eq!(local, TipOutcome::TrainChecked, "{local:?}");
    assert_eq!(peer, TipOutcome::TrainChecked, "{peer:?}");
    assert_eq!(phase(&fleet), Phase::Promoting);
}

#[test]
fn a_failed_check_that_leaves_the_listing_still_holds_the_train() {
    let fleet = setup();
    let (a, b) = pair();
    let pin = fleet.active().pin;
    let tip = &pin.head;
    fleet.world.work.set_checks(tip, vec![a.clone(), b.clone()]);
    fleet.world.work.set_outcome(tip, &a.check, Outcome::Fail);
    fleet
        .world
        .work
        .set_outcome(tip, &b.check, Outcome::Incomplete);
    let first = fleet.local().verify(&fleet.linux, tip).unwrap();
    assert!(matches!(first, TipOutcome::Waiting { .. }), "{first:?}");
    fleet.world.work.set_checks(tip, vec![b.clone()]);
    fleet.world.work.set_outcome(tip, &b.check, Outcome::Pass);
    // The failure is not erased: the relisting keeps it as an obligation and the train holds.
    let held = fleet.local().verify(&fleet.linux, tip);
    assert!(!matches!(held, Ok(TipOutcome::TrainChecked)), "{held:?}");
    assert_eq!(phase(&fleet), Phase::Verifying);
    let saved = journal::evidence(&fleet.db.lock().unwrap(), &pin).unwrap();
    assert_eq!(saved[0].failed, [a.key]);
    assert_ne!(fleet.world.master(), tip.clone());
}

/// A failed check listed again under a new input hash once made the round report both keys. The
/// hub refuses evidence that names a check twice, so every later round on the head was refused and
/// the train stalled.
#[test]
fn a_failed_check_listed_under_a_new_hash_still_holds_the_train() {
    let fleet = setup();
    let (a, b) = pair();
    let pin = fleet.active().pin;
    let tip = &pin.head;
    fleet.world.work.set_checks(tip, vec![a.clone(), b.clone()]);
    fleet.world.work.set_outcome(tip, &a.check, Outcome::Fail);
    fleet
        .world
        .work
        .set_outcome(tip, &b.check, Outcome::Incomplete);
    let first = fleet.local().verify(&fleet.linux, tip).unwrap();
    assert!(matches!(first, TipOutcome::Waiting { .. }), "{first:?}");
    let rehashed = check("a", 'c');
    fleet
        .world
        .work
        .set_checks(tip, vec![rehashed.clone(), b.clone()]);
    fleet
        .world
        .work
        .set_outcome(tip, &rehashed.check, Outcome::Pass);
    fleet.world.work.set_outcome(tip, &b.check, Outcome::Pass);
    let held = fleet.local().verify(&fleet.linux, tip);
    assert!(
        matches!(held, Ok(TipOutcome::Failed { .. })),
        "the hub accepts the relisting and the failure holds: {held:?}"
    );
    assert_eq!(phase(&fleet), Phase::Verifying);
    let saved = journal::evidence(&fleet.db.lock().unwrap(), &pin).unwrap();
    assert!(saved[0].required.contains(&a.key));
    assert_eq!(saved[0].failed, [a.key]);
    assert!(!saved[0].required.contains(&rehashed.key));
    assert_ne!(fleet.world.master(), tip.clone());
}

#[test]
fn the_hub_losing_a_platforms_evidence_between_rounds_does_not_stop_the_train() {
    let fleet = setup();
    let (a, b) = pair();
    let pin = first_round(&fleet, &a, &b);
    let tip = &pin.head;
    // The windows host saves its evidence, which the hub then loses.
    fleet.peer().verify(&fleet.windows, tip).unwrap();
    let lost = fleet
        .db
        .lock()
        .unwrap()
        .execute("DELETE FROM train_evidence WHERE platform='windows'", [])
        .unwrap();
    assert_eq!(lost, 1);
    fleet.world.work.set_outcome(tip, &b.check, Outcome::Pass);
    // The local host finishes first. The hub no longer counts windows as done without its row, so
    // the generation waits until the windows host reports again.
    fleet.local().verify(&fleet.linux, tip).unwrap();
    assert_eq!(phase(&fleet), Phase::Verifying);
    let peer = fleet.peer().verify(&fleet.windows, tip).unwrap();
    assert_eq!(peer, TipOutcome::TrainChecked, "{peer:?}");
    assert_eq!(fleet.active().pin, pin);
    assert_eq!(phase(&fleet), Phase::Promoting);
}

#[test]
fn a_daemon_restart_mid_round_resumes_the_attempt_on_the_same_pin() {
    let fleet = setup();
    let (a, b) = pair();
    let pin = first_round(&fleet, &a, &b);
    let tip = &pin.head;
    let before = fleet.world.work.runs().len();
    fleet.world.work.set_outcome(tip, &b.check, Outcome::Pass);
    // `fleet.local()` builds a verifier with no memory, as a restarted daemon has.
    let (local, peer) = both_hosts(&fleet, tip);
    assert_eq!(local, TipOutcome::TrainChecked, "{local:?}");
    assert_eq!(peer, TipOutcome::TrainChecked, "{peer:?}");
    assert_eq!(fleet.active().pin, pin);
    assert_eq!(phase(&fleet), Phase::Promoting);
    let ran: Vec<_> = fleet
        .world
        .work
        .runs()
        .into_iter()
        .skip(before)
        .flat_map(|r| r.2)
        .collect();
    assert!(
        !ran.contains(&a.check) || ran.iter().filter(|c| **c == a.check).count() == 1,
        "{ran:?}"
    );
}

#[test]
fn an_unreachable_hub_at_one_renewal_does_not_end_an_attribution() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let mut fleet = Fleet::new();
    let down = Arc::new(AtomicBool::new(true));
    let outage = down.clone();
    let renewed = fleet.renewals(move || {
        outage
            .swap(false, Ordering::SeqCst)
            .then(|| ignite_core::traits::Error::Unreachable("hub restarting".into()))
    });
    let master = fleet.world.master();
    let failed = fleet.attributing(&[master, commit(CUT)]);
    let pin = fleet.active().pin;

    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert!(!down.load(Ordering::SeqCst));
    assert!(renewed.load(Ordering::SeqCst) >= 3);
    let decision = fleet.decisions().remove(0);
    assert_eq!(decision.pin, pin);
    assert_eq!(decision.evidence, [failed.key]);
}
