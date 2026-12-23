//! A helper with no portable batch to run searches for the culprits of a train's failures while
//! the canonical host still verifies.

use super::helpers::{HELPER, fleet, owner_round, portable};
use super::*;

const LATER: &str = "cccc002";

/// A train of two landings whose first broke `alpha:alpha`. The helper takes a turn when the
/// canonical host starts `beta`, its last family. Returns the fleet and the helper's context.
fn failing_fleet() -> (Fleet, Context) {
    let (fleet, helper) = fleet(true);
    fleet.land(LATER, false);
    fleet.receipts();
    let checks = ["alpha", "beta"].map(|family| {
        let mut check = portable(family, if family == "alpha" { 'a' } else { 'b' });
        check.inputs = vec!["src/a".to_owned(), "src/b".to_owned()].into();
        check
    });
    let work = &fleet.world.work;
    for (at, hash) in [(CUT, Some('c')), (LATER, None)] {
        let mut listed = checks.to_vec();
        if let Some(hash) = hash {
            listed[0].key = portable("alpha", hash).key;
        }
        work.set_checks(&commit(at), listed);
        work.set_outcome(&commit(at), &checks[0].check, Outcome::Fail);
    }
    (fleet, helper)
}

/// Runs `act` with the helper's verifier when the canonical host starts `beta`.
fn while_verifying(
    fleet: &Fleet,
    helper: &Context,
    act: impl Fn(&mut TipVerifier, &Context) + Send + Sync + 'static,
) {
    let (work, ctx) = (fleet.world.work.clone(), helper.clone());
    fleet.world.work.before_batches.lock().unwrap().insert(
        "beta".into(),
        Arc::new(move || {
            act(
                &mut TipVerifier::new(work.clone(), "test").with_host(HELPER),
                &ctx,
            );
        }),
    );
}

/// The runs of `alpha:alpha` at the first landing on `machine`, each with whether it was fresh.
fn probes(fleet: &Fleet, machine: &str) -> Vec<bool> {
    fleet
        .world
        .work
        .runs()
        .into_iter()
        .filter(|(m, at, checks, _)| {
            m.to_string() == machine && *at == commit(CUT) && checks.contains(&name("alpha:alpha"))
        })
        .map(|(_, _, _, fresh)| fresh)
        .collect()
}

/// Release train 31's first check failed 1 hour and 57 minutes before its round ended, and the
/// search for its culprit waited for that end.
#[test]
fn a_helper_searches_while_the_train_verifies_and_the_canonical_search_reuses_its_verdicts() {
    let (fleet, helper) = failing_fleet();
    while_verifying(&fleet, &helper, |verifier, ctx| {
        let (_, outcome) = verifier.round(ctx, 0).unwrap().unwrap();
        assert_eq!(outcome, TipOutcome::TrainChecked);
        // Nothing has failed since, so the same failures are not searched again.
        assert_eq!(verifier.portable_candidate(ctx), None);
    });
    assert!(matches!(owner_round(&fleet), TipOutcome::Failed { .. }));
    assert_eq!(fleet.active().phase, Phase::Repairing);
    assert!(probes(&fleet, "m-3").contains(&false));
    assert_eq!(probes(&fleet, "m-1"), Vec::<bool>::new());

    fleet.recover();

    // The canonical host narrowed the search by the helper's stored failure, and confirmed the
    // culprit with its own fresh runs.
    let own = probes(&fleet, "m-1");
    assert!(!own.is_empty() && own.iter().all(|fresh| *fresh), "{own:?}");
    let train = fleet.active().pin.train;
    let owners = journal::repairs::owners(&fleet.db.lock().unwrap(), train).unwrap();
    let blamed: Vec<_> = owners
        .iter()
        .flat_map(|(_, repair)| &repair.evidence)
        .filter_map(|seen| seen.attribution.as_ref())
        .map(|report| (report.check.clone(), report.first_bad.clone()))
        .collect();
    assert_eq!(blamed, [(name("alpha:alpha"), commit(CUT))]);
}

#[test]
fn a_helper_stops_searching_when_the_train_moves_to_another_generation() {
    let (fleet, helper) = failing_fleet();
    let db = fleet.db.clone();
    fleet.world.work.on_run.lock().unwrap().insert(
        commit(CUT),
        Arc::new(move || {
            let changed = db
                .lock()
                .unwrap()
                .execute(
                    "UPDATE train_records SET record_json =
                     json_set(record_json, '$.pin.generation', 2)",
                    [],
                )
                .unwrap();
            assert_eq!(changed, 1);
        }),
    );
    while_verifying(&fleet, &helper, |verifier, ctx| {
        let (_, outcome) = verifier.round(ctx, 0).unwrap().unwrap();
        assert_eq!(outcome, TipOutcome::TrainChecked);
    });
    // The canonical host's own round fails here, because its generation is gone too.
    let _ = fleet.local().round(&fleet.linux, 0);
    // The first probe was under way when the train moved, and none followed it.
    assert_eq!(probes(&fleet, "m-3"), [false]);
}
