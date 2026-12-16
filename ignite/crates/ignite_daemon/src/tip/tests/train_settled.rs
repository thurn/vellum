//! With `[train] repair_after_verdicts`, a generation in which a check fails early still reports a
//! verdict for every obligation before the train enters repairing, and upkeep then files one
//! repair ticket that names every failure.

use super::*;
use ignite_core::tipround::UNMEASURED_BATCH;
use ignite_core::tipround::shared::train::Evidence;
use ignite_core::traits::Clock;
use ignite_hub::upkeep::Upkeep;

/// [`check`] in `family` instead of `unit`.
fn family_check(family: &str, text: &str) -> TipCheck {
    let mut tip_check = check(text, 'a');
    tip_check.check = name(&format!("{family}:{text}"));
    tip_check.key.check = tip_check.check.clone();
    tip_check.family = family.to_owned();
    tip_check
}

#[test]
fn an_early_failure_leaves_no_obligation_without_a_verdict_and_files_one_repair() {
    let mut fleet = Fleet::new();
    for ctx in [&mut fleet.linux, &mut fleet.windows] {
        ctx.config.train.repair_after_verdicts = true;
    }
    {
        // Linux alone verifies, so its evidence settles the generation.
        let mut policy = Policy::from_config(&fleet.linux.config);
        policy.train_platforms = [Os::Linux].into();
        candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();
    }
    fleet.receipts();
    let tip = commit(CUT);
    // One more check than an unmeasured batch holds, so `unit` runs in two batches. Its first
    // check fails in the first batch, and a check of `other` fails as well.
    let mut checks: Vec<_> = (0..=UNMEASURED_BATCH)
        .map(|n| family_check("unit", &format!("t{n:03}")))
        .collect();
    checks.extend([
        family_check("other", "early"),
        family_check("other", "late"),
    ]);
    let total = checks.len();
    fleet.world.work.set_checks(&tip, checks);
    for failing in ["unit:t000", "other:late"] {
        fleet
            .world
            .work
            .set_outcome(&tip, &name(failing), Outcome::Fail);
    }

    assert!(matches!(fleet.recover(), TipOutcome::Failed { .. }));
    let record = fleet.active();
    assert_eq!(record.phase, Phase::Repairing);
    let evidence: Vec<Evidence> =
        journal::evidence(&fleet.db.lock().unwrap(), &record.pin).unwrap();
    let [linux] = evidence.as_slice() else {
        panic!("{evidence:?}");
    };
    assert!(linux.listing_complete);
    assert_eq!(linux.required.len(), total);
    assert_eq!(linux.passed.len() + linux.failed.len(), total);
    let failed: Vec<_> = linux.failed.iter().map(|key| key.check.as_str()).collect();
    assert_eq!(failed.len(), 2, "{failed:?}");
    assert!(failed.contains(&"unit:t000") && failed.contains(&"other:late"));
    let last = format!("unit:t{UNMEASURED_BATCH:03}");
    assert!(linux.passed.iter().any(|key| key.check.as_str() == last));

    let tickets = Upkeep::new(None)
        .unwrap()
        .pass(&mut fleet.db.lock().unwrap(), fleet.world.clock.now())
        .unwrap()
        .tickets_filed;
    assert_eq!(tickets.len(), 1, "{tickets:?}");
    let repair = ignite_store::hub::tickets::load(&fleet.db.lock().unwrap(), &tickets[0])
        .unwrap()
        .unwrap();
    assert!(
        repair.body.contains("unit:t000") && repair.body.contains("other:late"),
        "{}",
        repair.body
    );
}
