//! A train round reports the passes it finds in the results cache before it builds or runs
//! anything, so a generation shows verdicts minutes after it starts rather than when the round
//! ends.

use super::selection::{fleet, scored};
use super::*;
use crate::checks::Scoring;
use ignite_core::tipround::shared::train::Evidence;

/// Release train 6's generation 3 started verifying after a repair, and its first macOS round
/// reported nothing for 40 minutes while it listed, built and waited for cores, though all but
/// 10 of its 25,312 verdicts were cached. Here generation 1 passes `cheap` and fails `edited`.
/// After the repair, `cheap` keeps its inputs and its pass is cached. The hub has that pass by
/// the time the round starts the repaired check's batches.
#[test]
fn a_round_reports_its_cached_passes_before_it_runs_checks() {
    for full in [false, true] {
        cached_pass_after_repair(full);
    }
}

fn cached_pass_after_repair(full: bool) {
    let (mut fleet, [cheap, _, edited]) = fleet(600);
    if full {
        fleet.linux.config.train.verify_minutes = 0;
        fleet.linux.config.train.deadline_minutes = 0;
        let mut policy = Policy::from_config(&fleet.linux.config);
        policy.train_platforms = [Os::Linux].into();
        candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();
    }
    *fleet.world.work.scoring.lock().unwrap() = Some(Scoring {
        areas: vec!["src".to_owned()],
        checks: vec![scored(&cheap, 5.0, 1.0), scored(&edited, 1.0, 1.0)],
    });
    let cut = commit(CUT);
    fleet
        .world
        .work
        .set_checks(&cut, vec![cheap.clone(), edited.clone()]);
    fleet
        .world
        .work
        .set_outcome(&cut, &edited.check, Outcome::Fail);
    assert_eq!(super::selection::verify(&fleet), Exit::Success);
    assert_eq!(fleet.active().phase, Phase::Repairing);

    let head = replace_pin(&fleet.db, &fleet.world.git, &fleet.linux, NOW);
    let mut repaired = edited.clone();
    repaired.key.hash = InputHash::new("f".repeat(64)).unwrap();
    fleet
        .world
        .work
        .set_checks(&head, vec![cheap.clone(), repaired.clone()]);
    fleet.world.work.runs.lock().unwrap().clear();
    let seen: Arc<Mutex<Option<Vec<Evidence>>>> = Arc::default();
    let (db, pin, saw) = (fleet.db.clone(), fleet.active().pin, seen.clone());
    let hook: fake::BeforeBatches = Arc::new(move || {
        let evidence = journal::evidence(&db.lock().unwrap(), &pin).unwrap();
        saw.lock().unwrap().get_or_insert(evidence);
    });
    fleet
        .world
        .work
        .before_batches
        .lock()
        .unwrap()
        .insert("unit".into(), hook);
    assert_eq!(super::selection::verify(&fleet), Exit::Success);

    let early = seen.lock().unwrap().take().expect("the round ran a batch");
    let early = early
        .into_iter()
        .find(|e| e.platform == Os::Linux)
        .expect("evidence before the batches");
    assert_eq!(early.passed, std::slice::from_ref(&cheap.key));
    assert!(early.failed.is_empty());
    assert!(early.required.contains(&repaired.key), "{early:?}");
    assert_eq!(
        fleet
            .world
            .work
            .runs()
            .into_iter()
            .flat_map(|r| r.2)
            .collect::<Vec<_>>(),
        [repaired.check]
    );
    assert_eq!(fleet.active().phase, Phase::Promoting);
}
