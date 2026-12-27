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

/// The failed checks and the repair tickets the hub held at one moment.
type Seen = Option<(Vec<String>, Vec<String>)>;

/// On release train 7 a check failed at 3:09 PM, but its round posted the failure only when it
/// ended, at about 3:48 PM. A failure now reaches the hub while the round's other families still
/// run: two families each fail one check, and whichever family runs second finds the first
/// family's failure already in the hub's evidence and a repair ticket already filed for it.
#[test]
fn a_failure_reaches_the_hub_and_files_its_repair_before_the_round_ends() {
    let mut fleet = Fleet::new();
    for ctx in [&mut fleet.linux, &mut fleet.windows] {
        ctx.config.train.repair_after_verdicts = true;
    }
    {
        let mut policy = Policy::from_config(&fleet.linux.config);
        policy.train_platforms = [Os::Linux].into();
        candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();
    }
    fleet.receipts();
    let tip = commit(CUT);
    fleet.world.work.set_checks(
        &tip,
        vec![
            family_check("unit", "fails"),
            family_check("unit", "passes"),
            family_check("other", "fails"),
            family_check("other", "passes"),
        ],
    );
    for failing in ["unit:fails", "other:fails"] {
        fleet
            .world
            .work
            .set_outcome(&tip, &name(failing), Outcome::Fail);
    }
    // What the hub held when the second family started: its failed checks and repair tickets.
    let seen: Arc<Mutex<Seen>> = Arc::default();
    let started = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    for family in ["unit", "other"] {
        let (db, clock, seen, started) = (
            fleet.db.clone(),
            fleet.world.clock.clone(),
            seen.clone(),
            started.clone(),
        );
        let hook: fake::BeforeBatches = Arc::new(move || {
            if started.fetch_add(1, std::sync::atomic::Ordering::SeqCst) != 1 {
                return;
            }
            let mut conn = db.lock().unwrap();
            let record = journal::status(&conn).unwrap().active.unwrap();
            let checks = journal::evidence(&conn, &record.pin)
                .unwrap()
                .iter()
                .flat_map(|e| e.failed.iter().map(|key| key.check.to_string()))
                .collect();
            let tickets = Upkeep::new(None)
                .unwrap()
                .pass(&mut conn, clock.now())
                .unwrap()
                .tickets_filed;
            *seen.lock().unwrap() = Some((checks, tickets));
        });
        fleet
            .world
            .work
            .on_family_run
            .lock()
            .unwrap()
            .insert((tip.clone(), family.to_owned()), hook);
    }

    assert!(matches!(fleet.recover(), TipOutcome::Failed { .. }));
    let (checks, tickets) = seen.lock().unwrap().take().expect("both families ran");
    assert_eq!(checks.len(), 1, "{checks:?}");
    assert_eq!(tickets.len(), 1, "{tickets:?}");
    // The round's own report still holds every verdict, and the generation then repairs.
    let record = fleet.active();
    assert_eq!(record.phase, Phase::Repairing);
    let evidence = journal::evidence(&fleet.db.lock().unwrap(), &record.pin).unwrap();
    assert_eq!(evidence[0].failed.len(), 2, "{evidence:?}");
}

/// A test's input hash covers the files its last run opened, so a run that opens other files
/// stores its result under a new hash. On release train 31 the first round threw away 1,102 such
/// verdicts. The next round listed the new hashes and found every pass, but the one failure had
/// to run again, and the generation waited 70 minutes for it.
#[test]
fn a_run_that_changes_its_own_input_hash_settles_the_generation_in_that_round() {
    for failing in [false, true] {
        let mut fleet = Fleet::new();
        for ctx in [&mut fleet.linux, &mut fleet.windows] {
            ctx.config.train.repair_after_verdicts = true;
        }
        {
            let mut policy = Policy::from_config(&fleet.linux.config);
            policy.train_platforms = [Os::Linux].into();
            candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();
        }
        fleet.receipts();
        let tip = commit(CUT);
        let listed = vec![
            family_check("unit", "fixed"),
            family_check("unit", "moved"),
            family_check("unit", "other"),
        ];
        let mut rehashed = listed.clone();
        for check in &mut rehashed[1..] {
            check.key.hash = "c".repeat(64).parse().unwrap();
        }
        fleet.world.work.set_checks(&tip, listed.clone());
        if failing {
            fleet
                .world
                .work
                .set_outcome(&tip, &rehashed[1].check, Outcome::Fail);
        }
        // From the moment the checks run, the head lists them under what they opened.
        let (work, at, new) = (fleet.world.work.clone(), tip.clone(), rehashed.clone());
        let hook: fake::BeforeBatches = Arc::new(move || work.set_checks(&at, new.clone()));
        fleet
            .world
            .work
            .on_family_run
            .lock()
            .unwrap()
            .insert((tip.clone(), "unit".into()), hook);

        let outcome = fleet.recover();
        let phase = if failing {
            assert!(matches!(outcome, TipOutcome::Failed { .. }), "{outcome:?}");
            Phase::Repairing
        } else {
            assert_eq!(outcome, TipOutcome::TrainChecked);
            Phase::Promoting
        };
        let record = fleet.active();
        assert_eq!(record.phase, phase);
        let evidence = journal::evidence(&fleet.db.lock().unwrap(), &record.pin).unwrap();
        let keys: Vec<_> = rehashed.iter().map(|check| check.key.clone()).collect();
        assert_eq!(evidence[0].required, keys);
        let failed = if failing { &keys[1..2] } else { &[] };
        assert_eq!(evidence[0].failed, failed);
        let ran: Vec<_> = fleet
            .world
            .work
            .runs()
            .into_iter()
            .flat_map(|run| run.2)
            .collect();
        assert_eq!(ran.len(), listed.len(), "each check runs once: {ran:?}");
    }
}

/// A failed build has its own report, which the hub used to handle as adding to the obligations
/// it held even when the round had listed some of them under new input hashes. On December 26 it
/// refused a round of release train 50 that had both, with 14,469 verdicts.
#[test]
fn a_round_with_a_failed_build_can_replace_an_obligation_whose_input_hash_moved() {
    let fleet = Fleet::new();
    {
        let mut policy = Policy::from_config(&fleet.linux.config);
        policy.train_platforms = [Os::Linux].into();
        policy.builds.insert("vet".into());
        candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();
    }
    fleet.receipts();
    let tip = commit(CUT);
    let mut build = family_check("vet", "broken");
    build.kind = TipCheckKind::Build;
    // The failure of `plain` is posted while the round runs, with every obligation under its
    // first key, so the hub holds the key of `unit:moved` that the final report replaces.
    let listed = vec![
        build.clone(),
        family_check("plain", "fails"),
        family_check("unit", "moved"),
    ];
    let mut rehashed = listed.clone();
    rehashed[2].key.hash = "c".repeat(64).parse().unwrap();
    fleet.world.work.set_checks(&tip, listed);
    for failing in [&rehashed[0], &rehashed[1]] {
        fleet
            .world
            .work
            .set_outcome(&tip, &failing.check, Outcome::Fail);
    }
    let (work, at, new) = (fleet.world.work.clone(), tip.clone(), rehashed.clone());
    let hook: fake::BeforeBatches = Arc::new(move || work.set_checks(&at, new.clone()));
    fleet
        .world
        .work
        .on_family_run
        .lock()
        .unwrap()
        .insert((tip, "unit".into()), hook);

    let outcome = fleet.recover();

    assert!(matches!(outcome, TipOutcome::Failed { .. }), "{outcome:?}");
    let record = fleet.active();
    assert_eq!(record.broken_build, Some(build.key));
    let evidence = journal::evidence(&fleet.db.lock().unwrap(), &record.pin).unwrap();
    let required: HashSet<_> = evidence[0].required.iter().cloned().collect();
    assert_eq!(required, rehashed.iter().map(|c| c.key.clone()).collect());
    assert_eq!(evidence[0].passed, [rehashed[2].key.clone()]);
    assert_eq!(evidence[0].failed.len(), 2);
}

/// Reports of a train round named only the path of a failed build's log, which no worker on
/// another machine can open.
#[test]
fn a_train_round_quotes_the_log_of_a_failed_build() {
    let fleet = Fleet::new();
    fleet.receipts();
    let tip = commit(CUT);
    let waiting = family_check("unit", "waits");
    fleet.world.work.set_checks(&tip, vec![waiting.clone()]);
    let work = &fleet.world.work;
    work.set_outcome(&tip, &waiting.check, Outcome::Incomplete);
    (work.unbuilt.lock().unwrap()).insert(waiting.check.clone(), "rust-tests".to_owned());
    let log = ignite_core::test_files::temp_dir()
        .join(format!("ignite-train-build-log-{}.txt", std::process::id()));
    std::fs::write(&log, "error[E0308]: mismatched types\n").unwrap();
    work.set_output(&waiting.check, log.to_str().unwrap());

    fleet.recover();

    let _ = std::fs::remove_file(&log);
    let reports = fleet.world.hub.incomplete_reports();
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert_eq!(reports[0].product.as_deref(), Some("rust-tests"));
    assert!(
        reports[0].output.contains("error[E0308]"),
        "{}",
        reports[0].output
    );
}
