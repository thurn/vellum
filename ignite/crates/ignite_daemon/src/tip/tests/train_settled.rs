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

/// Past the train's deadline, a failure starts the repair window at once, even with
/// `repair_after_verdicts` and a platform that has not reported: the train ships what it has
/// proved, so it no longer waits for every verdict before repairing.
#[test]
fn past_the_deadline_a_failure_starts_the_repair_before_every_verdict() {
    let mut fleet = Fleet::new();
    for ctx in [&mut fleet.linux, &mut fleet.windows] {
        ctx.config.train.repair_after_verdicts = true;
        ctx.config.train.deadline_minutes = 10;
    }
    {
        // Windows verifies too, and never reports, so the generation never settles.
        let mut policy = Policy::from_config(&fleet.linux.config);
        policy.train_platforms = [Os::Linux, Os::Windows].into();
        candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();
    }
    fleet.receipts();
    let tip = commit(CUT);
    fleet.world.work.set_checks(
        &tip,
        vec![
            family_check("unit", "fails"),
            family_check("unit", "passes"),
        ],
    );
    fleet
        .world
        .work
        .set_outcome(&tip, &name("unit:fails"), Outcome::Fail);
    // The deadline passes while the Linux round runs, before it reports, and within its lease.
    let clock = fleet.world.clock.clone();
    let once = std::sync::atomic::AtomicBool::new(false);
    let hook: fake::BeforeBatches = Arc::new(move || {
        if !once.swap(true, std::sync::atomic::Ordering::SeqCst) {
            clock.advance(11.0 * 60.0);
        }
    });
    fleet
        .world
        .work
        .before_batches
        .lock()
        .unwrap()
        .insert("unit".into(), hook);

    assert!(matches!(fleet.recover(), TipOutcome::Failed { .. }));
    let record = fleet.active();
    assert_eq!(record.phase, Phase::Verifying, "Windows has not reported");
    assert!(record.first_failure_at.is_some(), "{record:?}");
    assert!(record.defer_at.is_some(), "{record:?}");
    assert!(
        ignite_store::hub::train::settled::repairable(
            &fleet.db.lock().unwrap(),
            &record,
            fleet.world.clock.now()
        )
        .unwrap()
    );
}
