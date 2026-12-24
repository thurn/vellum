//! A family whose `stage` leaves it to the sweep after `master` moves does not run in a train's
//! rounds unless the train requires it, and does run in the sweep.

use super::selection::{fleet as selecting, verify};
use super::*;
use ignite_core::tipround::shared::train::Evidence;

/// A train of `cheap` and `nightly`, where `nightly` is cheap and valuable enough for the budget
/// but its family runs after `master` moves, and `setup` applied to its record.
fn train(
    setup: impl FnOnce(&mut Fleet, &TipCheck, &mut ignite_core::gate::GateCheck),
) -> (Fleet, TipCheck, TipCheck) {
    let (mut fleet, [nightly, _, cheap]) = selecting(1);
    fleet.linux.config.train.sweep_deferred = true;
    let scoring = fleet.world.work.clone();
    let mut record = scoring.scoring.lock().unwrap().as_ref().unwrap().checks[0].clone();
    record.held = true;
    setup(&mut fleet, &nightly, &mut record);
    scoring.scoring.lock().unwrap().as_mut().unwrap().checks[0] = record;
    fleet
        .world
        .work
        .set_checks(&commit(CUT), vec![cheap.clone(), nightly.clone()]);
    (fleet, nightly, cheap)
}

fn evidence(fleet: &Fleet) -> Evidence {
    let pin = fleet.active().pin;
    journal::evidence_with_deferred(&fleet.db.lock().unwrap(), &pin)
        .unwrap()
        .into_iter()
        .find(|e| e.platform == Os::Linux)
        .unwrap()
}

fn ran(fleet: &Fleet, from: usize) -> Vec<CheckName> {
    fleet.world.work.runs()[from..]
        .iter()
        .flat_map(|run| run.2.clone())
        .collect()
}

/// On December 23 a landing named the startup count as a displaced catch, so release train 31
/// ran it. The train now ships without it, and the first sweep of the new `master` runs it.
#[test]
fn a_train_leaves_a_nightly_family_to_the_sweep_even_as_a_displaced_catch() {
    for displaced in [false, true] {
        let (fleet, nightly, cheap) = train(|fleet, nightly, _| {
            if displaced {
                candidate_round::accept_catches(
                    &fleet.db.lock().unwrap(),
                    &commit(CUT),
                    std::slice::from_ref(&nightly.check),
                    NOW,
                )
                .unwrap();
            }
        });
        assert_eq!(verify(&fleet), Exit::Success);
        assert_eq!(fleet.active().phase, Phase::Promoting);
        assert_eq!(ran(&fleet, 0), [cheap.check]);
        let evidence = evidence(&fleet);
        assert_eq!(evidence.deferred, [nightly.key]);
        // The round never asks its listing for the check, and tells the hub so.
        let dropped = displaced.then(|| nightly.check.clone());
        assert_eq!(evidence.dropped_witnesses, Vec::from_iter(dropped));

        let mut verifier = fleet.local();
        let mut round = || verifier.round(&fleet.linux, 0).unwrap().unwrap().1;
        assert_eq!(round(), TipOutcome::Verified);
        assert_eq!(round(), TipOutcome::Recovered);
        fleet.complete();
        let before = fleet.world.work.runs().len();
        assert_eq!(
            round(),
            TipOutcome::Swept {
                ran: 1,
                failed: vec![]
            }
        );
        assert_eq!(ran(&fleet, before), [nightly.check]);
    }
}

#[test]
fn a_train_that_edits_a_nightly_check_requires_it() {
    let (fleet, nightly, _) = train(|_, _, record| record.edited = true);
    assert_eq!(verify(&fleet), Exit::Success);
    assert!(ran(&fleet, 0).contains(&nightly.check));
    assert!(evidence(&fleet).deferred.is_empty());
}
