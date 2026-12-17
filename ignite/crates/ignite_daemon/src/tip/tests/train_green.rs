//! In train mode a round verifies a train's head, not the `staging` tip. A canonical verifier
//! that no train needs runs the build checks of the newest `staging` tip and moves `green`
//! there, while `master` still moves only when a train promotes.

use super::*;

const LATER: &str = "cccc002";

/// `vet:<text>`, a check of the build family `vet`.
fn vet(text: &str, hash: char) -> TipCheck {
    let mut check = check(text, hash);
    check.check = name(&format!("vet:{text}"));
    check.key.check = check.check.clone();
    check.family = "vet".to_owned();
    check.kind = TipCheckKind::Build;
    check
}

/// A fleet with `green` at the base, whose Linux verifier has passed the train's generation at
/// the cut while Windows has not, and a new `staging` tip, `LATER`, listing `vet:a` and
/// `unit:b`.
fn verifying() -> (Fleet, TipVerifier) {
    let mut fleet = Fleet::new();
    for ctx in [&mut fleet.linux, &mut fleet.windows] {
        ctx.config.repository.green = Some("green".to_owned());
    }
    fleet.world.git.set_tip("green", fleet.world.master());
    let cut = commit(CUT);
    fleet.world.work.set_checks(&cut, vec![check("a", 'e')]);
    let mut verifier = fleet.local();
    assert_eq!(round(&fleet, &mut verifier).1, TipOutcome::TrainChecked);
    assert_eq!(fleet.active().phase, Phase::Verifying);
    fleet.land(LATER, false);
    fleet
        .world
        .work
        .set_checks(&commit(LATER), vec![vet("a", 'f'), check("b", 'c')]);
    (fleet, verifier)
}

fn round(fleet: &Fleet, verifier: &mut TipVerifier) -> (Commit, TipOutcome) {
    verifier.round(&fleet.linux, 0).unwrap().unwrap()
}

/// The checks run at `LATER`, in order.
fn ran_later(fleet: &Fleet) -> Vec<CheckName> {
    fleet
        .world
        .work
        .runs()
        .into_iter()
        .filter(|run| run.1 == commit(LATER))
        .flat_map(|run| run.2)
        .collect()
}

#[test]
fn a_new_staging_tip_whose_builds_pass_moves_green_while_a_train_verifies() {
    let (fleet, mut verifier) = verifying();
    let base = fleet.world.master();

    let (tip, outcome) = round(&fleet, &mut verifier);

    assert_eq!(tip, commit(LATER));
    assert_eq!(outcome, TipOutcome::BuildsChecked { moved: true });
    assert_eq!(fleet.world.git.tip("green").unwrap(), commit(LATER));
    assert_eq!(ran_later(&fleet), [name("vet:a")]);
    assert_eq!(fleet.world.master(), base);
    assert_eq!(fleet.active().phase, Phase::Verifying);
    assert_eq!(fleet.active().pin.head, commit(CUT));
    // `green` is at the tip, so no round for it is due until `staging` moves again.
    assert!(verifier.next_candidate(&fleet.linux).unwrap().is_none());
}

#[test]
fn a_failing_build_at_the_staging_tip_leaves_green_and_is_not_run_again() {
    let (fleet, mut verifier) = verifying();
    let base = fleet.world.master();
    fleet
        .world
        .work
        .set_outcome(&commit(LATER), &name("vet:a"), Outcome::Fail);

    let (_, outcome) = round(&fleet, &mut verifier);

    assert_eq!(outcome, TipOutcome::BuildsChecked { moved: false });
    assert_eq!(fleet.world.git.tip("green").unwrap(), base);
    assert!(fleet.world.hub.regressions().is_empty());
    assert_eq!(fleet.active().phase, Phase::Verifying);
    assert!(verifier.next_candidate(&fleet.linux).unwrap().is_none());
}
