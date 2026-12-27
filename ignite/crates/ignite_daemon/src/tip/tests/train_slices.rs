use super::*;
use crate::checks::Scoring;

fn setup(shares: bool) -> Fleet {
    let mut fleet = Fleet::new();
    for ctx in [&mut fleet.linux, &mut fleet.windows] {
        ctx.config.candidate.platform_shares = true;
        ctx.config.gate.zero_extra_builds = shares;
        ctx.config.gate.family_shares = shares;
        ctx.config.tip.seconds = 0.01;
    }
    let mut policy = Policy::from_config(&fleet.linux.config);
    policy.rotation.insert("unit".into());
    candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();
    assert_eq!(
        fleet.local().next_target(&fleet.linux).unwrap(),
        Some(commit(CUT))
    );
    fleet
}

fn priced(check: &TipCheck, seconds: f64) -> ignite_core::gate::GateCheck {
    let mut score = budget::scored(check.check.as_str(), 0);
    score.share = Some(ignite_core::score::shares::Share {
        value: 1.0,
        seconds,
        limit: 1.0,
    });
    score
}

/// A round whose checks need three slices of the hub's CPU allowance reports its evidence after
/// each one and goes on under the same lease, so it finishes the generation without ending and
/// paying for a second listing, cache lookup and upload. Train 5's first generation took 27
/// rounds over 6.5 hours, each ending when its slice was spent.
#[test]
fn a_round_runs_every_slice_of_the_allowance_before_both_hosts_finish() {
    for shares in [false, true] {
        let fleet = setup(shares);
        let world = &fleet.world;
        let db = &fleet.db;
        let pin = fleet.active().pin;
        let tip = &pin.head;
        let mut checks = vec![check("a", 'a'), check("b", 'b'), check("c", 'c')];
        checks[0].reuse = false;
        checks[0].kind = TipCheckKind::Build;
        let mut peer = check("peer", 'd');
        peer.key.platform = Some(Os::Windows);
        checks.push(peer);
        world.store(&check("b", 'f').key, Outcome::Pass, "m-1");
        *world.work.scoring.lock().unwrap() = Some(Scoring {
            checks: checks
                .iter()
                .zip([25., 25., 90., 1.])
                .map(|(c, s)| priced(c, s))
                .collect(),
            areas: vec![],
        });
        world.work.set_checks(tip, checks.clone());
        assert_eq!(
            fleet.local().verify(&fleet.linux, tip).unwrap(),
            TipOutcome::TrainChecked
        );
        {
            let conn = db.lock().unwrap();
            let local = journal::evidence(&conn, &pin).unwrap().pop().unwrap();
            assert_eq!(local.required.len(), 3);
            assert_eq!(local.passed.len(), 3);
            assert_eq!(
                journal::status(&conn).unwrap().active.unwrap().phase,
                Phase::Verifying
            );
        }
        assert_eq!(
            fleet.peer().verify(&fleet.windows, tip).unwrap(),
            TipOutcome::TrainChecked
        );
        let ran: Vec<_> = world
            .work
            .runs()
            .into_iter()
            .flat_map(|run| run.2)
            .collect();
        assert_eq!(
            ran,
            checks.iter().map(|c| c.check.clone()).collect::<Vec<_>>()
        );
        let conn = db.lock().unwrap();
        assert_eq!(
            journal::status(&conn).unwrap().active.unwrap().phase,
            Phase::Promoting
        );
        assert_eq!(journal::evidence(&conn, &pin).unwrap().len(), 2);
        assert_eq!(world.master(), commit("aaaa000"));
    }
}

#[test]
/// A key whose input hash changes on the same head, as when a newly deployed Ignite lists its
/// family differently, is relisted and verified under its new inputs. Refusing the round
/// instead stalled the first release train for hours with no failure and no alert.
fn a_missing_listing_cannot_finish_the_generation_and_a_changed_key_is_relisted() {
    let fleet = setup(true);
    let world = &fleet.world;
    let db = &fleet.db;
    let pin = fleet.active().pin;
    let tip = &pin.head;
    let mut first = check("first", 'a');
    first.reuse = false;
    world.work.set_checks(tip, vec![first.clone()]);
    world.work.unlisted.lock().unwrap().insert(
        tip.clone(),
        vec![Unlisted {
            name: name("other:listing"),
            family: "other".into(),
            platforms: vec![Os::Linux],
            reportable: true,
            message: "unavailable".into(),
        }],
    );
    let local = || fleet.local().verify(&fleet.linux, tip);
    assert!(matches!(local().unwrap(), TipOutcome::Waiting { .. }));
    let saved_missing = journal::evidence(&db.lock().unwrap(), &pin)
        .unwrap()
        .remove(0);
    assert!(!saved_missing.listing_complete);
    assert_eq!(saved_missing.failed_listings, vec![name("other:listing")]);
    world.work.unlisted.lock().unwrap().clear();
    let changed = check("first", 'b');
    world.work.set_checks(tip, vec![changed.clone()]);
    assert_eq!(local().unwrap(), TipOutcome::TrainChecked);
    let saved = journal::evidence(&db.lock().unwrap(), &pin)
        .unwrap()
        .remove(0);
    assert!(saved.listing_complete);
    assert!(saved.failed_listings.is_empty());
    assert_eq!(saved.required, std::slice::from_ref(&changed.key));
    assert_eq!(saved.passed, [changed.key]);
    candidate_round::accept_catches(
        &db.lock().unwrap(),
        tip,
        &[name("unit:missing")],
        ignite_core::time::Timestamp::EPOCH,
    )
    .unwrap();
    let current = fleet.active();
    assert_ne!(current.pin, pin);
    assert!(
        journal::evidence(&db.lock().unwrap(), &current.pin)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        fleet.peer().verify(&fleet.windows, tip).unwrap(),
        TipOutcome::TrainChecked
    );
    // No listing names the late witness. The hub keeps Linux's evidence but does not promote,
    // and asks Linux, whose listing holds the witness's family, to list the head again.
    local().unwrap();
    assert_eq!(fleet.active().phase, Phase::Verifying);
    assert_eq!(
        journal::evidence(&db.lock().unwrap(), &current.pin)
            .unwrap()
            .len(),
        2
    );
    local().unwrap();
    assert_eq!(fleet.active().phase, Phase::Verifying);
}

#[test]
fn a_failure_does_not_stop_an_independent_family_and_incomplete_work_retries() {
    let fleet = setup(true);
    let world = &fleet.world;
    let db = &fleet.db;
    let pin = fleet.active().pin;
    let tip = &pin.head;
    let bad = check("bad", 'b');
    let mut later = check("later", 'c');
    later.family = "zeta".into();
    later.check = name("zeta:later");
    later.key.check.clone_from(&later.check);
    world.work.set_checks(tip, vec![bad.clone(), later.clone()]);
    world.work.set_outcome(tip, &bad.check, Outcome::Fail);
    world
        .work
        .set_outcome(tip, &later.check, Outcome::Incomplete);
    assert!(matches!(
        fleet.local().verify(&fleet.linux, tip).unwrap(),
        TipOutcome::Waiting { .. }
    ));
    let partial = journal::evidence(&db.lock().unwrap(), &pin)
        .unwrap()
        .pop()
        .unwrap();
    assert_eq!(partial.failed, [bad.key]);
    assert!(partial.passed.is_empty());
    world.work.set_outcome(tip, &later.check, Outcome::Pass);
    assert!(matches!(
        fleet.local().verify(&fleet.linux, tip).unwrap(),
        TipOutcome::Failed { .. }
    ));
    assert_eq!(
        fleet.peer().verify(&fleet.windows, tip).unwrap(),
        TipOutcome::TrainChecked
    );
    assert_eq!(fleet.active().phase, Phase::Repairing);
    let ran: Vec<_> = world
        .work
        .runs()
        .into_iter()
        .flat_map(|run| run.2)
        .collect();
    assert_eq!(ran, [bad.check, later.check.clone(), later.check]);
}

#[test]
fn a_run_with_inputs_the_head_does_not_list_is_run_again() {
    let fleet = setup(true);
    let world = &fleet.world;
    let db = &fleet.db;
    let pin = fleet.active().pin;
    let original = check("changes", 'a');
    world.work.set_checks(&pin.head, vec![original.clone()]);
    let work = world.work.clone();
    let tip = pin.head.clone();
    world.work.on_run.lock().unwrap().insert(
        tip.clone(),
        Arc::new(move || {
            work.set_checks(&tip, vec![check("changes", 'b')]);
        }),
    );
    // The run named other inputs than the head's, as in a tree whose files were changed: each
    // listing of the head still gives the original key.
    let (work, tip, listed) = (world.work.clone(), pin.head.clone(), original.clone());
    *world.work.before_listing.lock().unwrap() = Some(Arc::new(move |_| {
        work.set_checks(&tip, vec![listed.clone()]);
    }));
    let result = fleet.local().verify(&fleet.linux, &pin.head).unwrap();
    assert_eq!(result, TipOutcome::TrainChecked);
    assert_eq!(world.work.runs().len(), 2, "the first run is no verdict");
    let evidence = journal::evidence(&db.lock().unwrap(), &pin)
        .unwrap()
        .pop()
        .unwrap();
    assert_eq!(evidence.required, std::slice::from_ref(&original.key));
    assert_eq!(evidence.passed, [original.key]);
    assert!(evidence.failed.is_empty());
}

#[test]
fn three_identical_conflicts_back_off_until_a_retry_or_new_generation() {
    use ignite_core::traits::Error;
    use std::sync::atomic::{AtomicUsize, Ordering};

    let fleet = setup(true);
    let pin = fleet.active().pin;
    let reason = "no landing tree became available for the train listing";
    let queued = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    let mut windows_check = check("windows", 'a');
    windows_check.key.platform = Some(Os::Windows);
    fleet.world.work.set_checks(&pin.head, vec![windows_check]);
    let listings = Arc::new(AtomicUsize::new(0));
    let count = listings.clone();
    *fleet.world.work.before_listing.lock().unwrap() = Some(Arc::new(move |phase| {
        // Every round begins with its build families.
        if phase != ListingPhase::Build {
            return;
        }
        count.fetch_add(1, Ordering::Relaxed);
    }));
    let path = ignite_core::test_files::temp_dir().join("train-conflicts.db");
    let local = || {
        fleet
            .local()
            .with_memory(ignite_store::local::open(&path).unwrap())
    };
    let script = |text: &str| {
        fleet
            .world
            .work
            .listing_errors
            .lock()
            .unwrap()
            .insert(fleet.linux.machine.clone(), Error::Conflict(text.into()));
    };
    let round = || local().round(&fleet.linux, 0);
    script("another conflict");
    assert!(matches!(round(), Err(Error::Conflict(_))));
    script(reason);
    for count in 1..=3 {
        assert_eq!(round(), Err(Error::Conflict(reason.into())));
        assert_eq!(
            fleet.active().blocked.as_deref(),
            (count == 3).then_some(reason)
        );
    }

    fleet.world.clock.advance(1799.0);
    assert_eq!(round().unwrap(), None);
    assert_eq!(listings.load(Ordering::Relaxed), 4);
    assert!(matches!(
        local().verify_selected(&fleet.linux, &queued),
        Err(Error::Conflict(_))
    ));
    assert_eq!(listings.load(Ordering::Relaxed), 4);
    assert_eq!(
        fleet.peer().round(&fleet.windows, 0).unwrap(),
        Some((pin.head.clone(), TipOutcome::TrainChecked))
    );

    fleet.world.clock.advance(1.0);
    assert_eq!(round(), Err(Error::Conflict(reason.into())));
    let after_retry = listings.load(Ordering::Relaxed);
    assert_eq!(after_retry, 6);
    assert_eq!(round().unwrap(), None);
    assert_eq!(listings.load(Ordering::Relaxed), after_retry);

    let mut policy = Policy::from_config(&fleet.linux.config);
    policy.builds.insert("changed".into());
    candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();
    let current = fleet.active();
    assert_eq!(current.pin.generation, pin.generation + 1);
    assert_eq!(current.pin.head, pin.head);
    assert_eq!(current.blocked, None);
    assert_eq!(round(), Err(Error::Conflict(reason.into())));
    assert_eq!(listings.load(Ordering::Relaxed), after_retry + 1);
    assert_eq!(fleet.active().blocked, None);

    for _ in 0..2 {
        assert_eq!(round(), Err(Error::Conflict(reason.into())));
    }
    assert_eq!(fleet.active().blocked.as_deref(), Some(reason));
    fleet.world.work.listing_errors.lock().unwrap().clear();
    fleet.world.clock.advance(1800.0);
    assert_eq!(round().unwrap(), Some((pin.head, TipOutcome::TrainChecked)));
    assert_eq!(fleet.active().blocked, None);
}

/// A round selected before the train's deadline ends after the slice in which the deadline
/// passes, so the next round selects again under the deadline's rule. Train 11's third
/// generation began 11 minutes before its deadline, and its one round went on running 17,163
/// kept checks for about two hours past it.
#[test]
fn a_round_ends_after_the_slice_in_which_the_deadline_passes() {
    let mut fleet = setup(false);
    fleet.linux.config.train.deadline_minutes = 10;
    let world = &fleet.world;
    let pin = fleet.active().pin;
    let tip = &pin.head;
    let mut checks = vec![check("a", 'a'), check("b", 'b'), check("c", 'c')];
    checks[0].reuse = false;
    checks[0].kind = TipCheckKind::Build;
    *world.work.scoring.lock().unwrap() = Some(Scoring {
        checks: checks
            .iter()
            .zip([25., 25., 90.])
            .map(|(c, s)| priced(c, s))
            .collect(),
        areas: vec![],
    });
    world.work.set_checks(tip, checks.clone());
    let clock = world.clock.clone();
    let once = std::sync::atomic::AtomicBool::new(false);
    let hook: fake::BeforeBatches = Arc::new(move || {
        if !once.swap(true, std::sync::atomic::Ordering::SeqCst) {
            clock.advance(11.0 * 60.0);
        }
    });
    world
        .work
        .before_batches
        .lock()
        .unwrap()
        .insert("unit".into(), hook);
    let outcome = fleet.local().verify(&fleet.linux, tip).unwrap();
    let ran: Vec<_> = world
        .work
        .runs()
        .into_iter()
        .flat_map(|run| run.2)
        .collect();
    assert!(
        !ran.contains(&checks[2].check),
        "the round ran a slice after the deadline: {ran:?}, {outcome:?}"
    );
    assert!(matches!(outcome, TipOutcome::Waiting { .. }), "{outcome:?}");
    assert_eq!(fleet.active().phase, Phase::Verifying);
}

#[test]
fn a_repeated_listing_failure_survives_a_fresh_verifier_on_the_same_pin() {
    let fleet = setup(true);
    let pin = fleet.active().pin;
    let work = &fleet.world.work;
    let tip = &pin.head;
    work.set_checks(tip, vec![check("first", 'a')]);
    work.repeated_listings
        .lock()
        .unwrap()
        .insert("other".into());
    work.unlisted.lock().unwrap().insert(
        tip.clone(),
        vec![Unlisted {
            name: name("other:listing"),
            family: "other".into(),
            platforms: vec![Os::Linux],
            reportable: true,
            message: "panic in inventory".into(),
        }],
    );
    for _ in 0..2 {
        assert!(matches!(
            fleet.local().verify(&fleet.linux, tip).unwrap(),
            TipOutcome::Waiting { .. }
        ));
        let saved = journal::evidence(&fleet.db.lock().unwrap(), &pin)
            .unwrap()
            .remove(0);
        assert!(!saved.listing_complete);
        assert_eq!(saved.failed_listings, [name("other:listing")]);
        assert_eq!(
            saved.listing_failures[&name("other:listing")].output,
            "panic in inventory"
        );
        assert!(fleet.world.hub.incomplete_reports().is_empty());
        work.repeated_listings.lock().unwrap().clear();
        work.unlisted.lock().unwrap().clear();
    }
}
