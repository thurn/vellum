//! A verifying round stops soon after the hub moves its train to a new generation.
//!
//! Upkeep recut release train 4 on December 16 moments after a round on the Mac had claimed the
//! old generation. The round ran batches for the retired generation for 19 minutes, until its
//! lease renewal at half a lease failed, and no round could verify the new generation meanwhile.

use super::*;
use ignite_store::hub::train::switch_offs;
use std::sync::atomic::Ordering;
use std::time::Duration;

#[test]
fn a_verifying_round_stops_within_one_tick_after_a_recut() {
    let mut fleet = Fleet::new();
    let renewed = fleet.renewals(|| None);
    assert_eq!(
        fleet.local().next_target(&fleet.linux).unwrap(),
        Some(commit(CUT))
    );
    let pin = fleet.active().pin;
    let world = &fleet.world;
    world.work.set_checks(&pin.head, vec![check("long", 'a')]);
    world
        .work
        .until_stopped
        .lock()
        .unwrap()
        .insert(pin.head.clone());
    // Once the round has claimed the generation and its batch runs, upkeep moves the train to
    // the next generation on the same head. A recut before the batch's claim could stop the
    // round first, and then no command would run for it to stop.
    let db = fleet.db.clone();
    let machine = fleet.linux.machine.clone();
    let recut_pin = pin.clone();
    *world.work.once_waiting.lock().unwrap() = Some(Arc::new(move || {
        let mut conn = db.lock().unwrap();
        let tx = conn.transaction().unwrap();
        switch_offs::recut(&tx, &recut_pin, &machine, "a recut", NOW).unwrap();
        tx.commit().unwrap();
    }));

    // The hub's clock stands still, so the lease is never due for renewal: only the timer's
    // question whether the lease is still current can find that the generation changed.
    let result = fleet
        .local()
        .renewing_claims_every(Duration::from_millis(20))
        .verify(&fleet.linux, &pin.head);

    assert_eq!(*world.work.stopped.lock().unwrap(), 1, "{result:?}");
    let error = result.unwrap_err().to_string();
    assert!(error.contains("the train lease was lost"), "{error}");
    assert_eq!(renewed.load(Ordering::SeqCst), 0);
    assert_eq!(fleet.active().pin.generation, pin.generation + 1);
}

/// The tip loop stops a round whose generation the hub has ended, while the round's command
/// still runs, and the next turn starts the new generation's round at once. On December 17 and
/// 18 the Mac's round lost its lease to a new generation while rerunning a long check, and the
/// rerun went on for 2 to 5 minutes before the new generation's round could start.
#[test]
fn the_tip_loop_stops_a_round_whose_generation_ended() {
    let fleet = Fleet::new();
    assert_eq!(
        fleet.local().next_target(&fleet.linux).unwrap(),
        Some(commit(CUT))
    );
    let pin = fleet.active().pin;
    let world = &fleet.world;
    world.work.set_checks(&pin.head, vec![check("long", 'a')]);
    world
        .work
        .until_stopped
        .lock()
        .unwrap()
        .insert(pin.head.clone());
    // Upkeep recuts the train once the round has claimed the generation and its batch runs.
    let (db, machine, recut_pin) = (fleet.db.clone(), fleet.linux.machine.clone(), pin.clone());
    *world.work.once_waiting.lock().unwrap() = Some(Arc::new(move || {
        let mut conn = db.lock().unwrap();
        let tx = conn.transaction().unwrap();
        switch_offs::recut(&tx, &recut_pin, &machine, "a recut", NOW).unwrap();
        tx.commit().unwrap();
    }));
    let ctx = fleet.linux.clone();
    let server = Arc::new(
        crate::server::Server::new(ctx.clone(), crate::server::Registry::default(), None).unwrap(),
    );
    // The round's own lease timer asks the hub only every minute, so a stop within the test's
    // time comes from the loop.
    let verb = TipRoundVerb::new(world.work.clone(), "test", "local", None);
    let mut tips = TipLoop::new(server, Arc::new(verb)).poll_every(Duration::from_millis(10));

    let started = std::time::Instant::now();
    let stopped = tips.turn(&ctx, 0);
    assert!(started.elapsed() < Duration::from_secs(30), "{stopped:?}");
    assert_eq!(*world.work.stopped.lock().unwrap(), 1, "{stopped:?}");
    let next = fleet.active().pin;
    assert_eq!(next.generation, pin.generation + 1);

    // The new generation's checks pass.
    world.work.until_stopped.lock().unwrap().clear();

    let (tip, outcome) = tips.turn(&ctx, 3600).unwrap().unwrap();
    assert_eq!(tip, next.head);
    assert_eq!(outcome, TipOutcome::TrainChecked, "{stopped:?}");
}

/// While a round verifies a train, the machine counts as busy even between the round's
/// commands, when no command holds a core, so no idle prebuild starts. On December 23, 2026
/// idle work used more CPU on cygnus than the round of train 33 it ran beside.
#[test]
fn no_idle_prebuild_starts_while_a_train_verifies_on_the_machine() {
    let fleet = Fleet::new();
    let head = fleet.local().next_target(&fleet.linux).unwrap().unwrap();
    let world = &fleet.world;
    world.work.set_checks(&head, vec![check("unit", 'a')]);
    let ctx = fleet.linux.clone();
    // The daemon's own database, which lists its running verbs.
    let db = Arc::new(std::sync::Mutex::new(
        ignite_store::local::open_in_memory().unwrap(),
    ));
    let server = Arc::new(
        crate::server::Server::new(ctx.clone(), crate::server::Registry::default(), Some(db))
            .unwrap(),
    );
    let idle = crate::sched::Ledger::new(crate::sched::Limits::from_cores(
        16,
        &ignite_core::capacity::derive(&ignite_core::capacity::MachineFacts {
            os: ignite_core::config::Os::Linux,
            physical_cores: 12,
            logical_cores: 20,
            memory_mb: 65_536,
            disk_total_gb: 1_000,
        }),
        std::collections::BTreeMap::new(),
    ))
    .status();
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let (during, asked, status) = (seen.clone(), server.clone(), idle.clone());
    world.work.before_batches.lock().unwrap().insert(
        "unit".into(),
        Arc::new(move || {
            let quiet = crate::main::machine_is_quiet(&asked, &status);
            during.lock().unwrap().push(quiet);
        }),
    );
    assert!(crate::main::machine_is_quiet(&server, &idle));
    let verb = TipRoundVerb::new(world.work.clone(), "test", "local", None);
    let mut tips =
        TipLoop::new(server.clone(), Arc::new(verb)).poll_every(Duration::from_millis(10));
    tips.turn(&ctx, 0).unwrap().unwrap();
    assert_eq!(*seen.lock().unwrap(), [false]);
    assert!(crate::main::machine_is_quiet(&server, &idle));
}

/// On release train 65, generation 2, two hosts built a program separately after
/// already building it with another program in the same tree. A repair can leave
/// both programs unchanged or change the library they embed.
#[test]
fn a_train_reuses_the_bundled_program_only_at_matching_inputs() {
    use crate::build::tests::programs_tests::{
        bundled_programs, tool_contents_for_check, write_tool,
    };
    use crate::steps::{Kind, Steps, Work};
    use ignite_core::protocol::Class;
    use ignite_core::traits::{BuildResult, Builds};

    for edited in [false, true] {
        let fleet = Fleet::new();
        let (builds, tree, path) = bundled_programs(&format!("train-bundle-{edited}"), false);
        let steps = Steps::new(fleet.world.clock.clone());
        let run = |head: &Commit, hash: char, expected: &'static str| {
            // Both checks need new verdicts even when the repair only changes check inputs.
            let checks = [check("both", hash), check("tool", hash)];
            let work = &fleet.world.work;
            work.set_checks(head, checks.to_vec());
            let activity = steps.begin(
                Kind::Verb("tip-round".into()),
                Work {
                    class: Some(Class::Tip),
                    ..Work::default()
                },
            );
            let (tip, manager, tree, path) = (
                activity.clone(),
                builds.manager.clone(),
                tree.clone(),
                path.clone(),
            );
            work.on_run.lock().unwrap().insert(
                head.clone(),
                Arc::new(move || {
                    let _entered = tip.enter();
                    let result = manager.ensure(&tree, "bundle", &[]);
                    assert!(
                        matches!(result, BuildResult::Built { .. } | BuildResult::Current),
                        "{result:?}"
                    );
                    // Another command has replaced the live executable.
                    write_tool(&path, "unrelated");
                    assert!(matches!(
                        manager.ensure(&tree, "programs", &[]),
                        BuildResult::Current
                    ));
                    assert_eq!(tool_contents_for_check(&path), expected);
                }),
            );
            assert_eq!(selection::verify(&fleet), Exit::Success);
            assert!(!work.on_run.lock().unwrap().contains_key(head));
            let pin = fleet.active().pin;
            let evidence = journal::evidence(&fleet.db.lock().unwrap(), &pin)
                .unwrap()
                .into_iter()
                .find(|e| e.platform == Os::Linux)
                .unwrap();
            assert_eq!(evidence.required.len(), checks.len());
            for check in checks {
                assert!(evidence.passed.contains(&check.key));
            }
            assert_eq!(activity.waited_for("build-outputs"), None);
            assert_eq!(activity.waited_for("outputs-in-use"), None);
        };
        run(&commit(CUT), 'a', "original");
        assert_eq!(builds.launched_builds(), 1);
        let head = fleet.repair();
        if edited {
            builds.edit_program_input();
            write_tool(&path, "repaired");
        }
        run(&head, 'b', if edited { "repaired" } else { "original" });
        assert_eq!(builds.launched_builds(), 1 + usize::from(edited));
    }
}

/// A verifying round that loses its lease while listing families (for instance after the machine
/// sleeps past the lease expiry on an unchanged generation) stops listing at once instead of
/// running every family's listing to completion and holding the tip loop hostage.
#[test]
fn a_verifying_round_stops_listing_when_its_lease_is_lost() {
    use crate::steps::{Kind, Steps, Work};
    use ignite_core::protocol::Class;
    use std::sync::atomic::AtomicBool;

    let fleet = Fleet::new();
    assert_eq!(
        fleet.local().next_target(&fleet.linux).unwrap(),
        Some(commit(CUT))
    );
    let pin = fleet.active().pin;
    let world = &fleet.world;
    world.work.set_checks(&pin.head, vec![check("long", 'a')]);

    let db = fleet.db.clone();
    let stopped_listing = Arc::new(AtomicBool::new(false));
    let seen = stopped_listing.clone();
    *world.work.before_listing.lock().unwrap() = Some(Arc::new(move |phase| {
        if phase != ListingPhase::Other {
            return;
        }
        // Revoke the lease while leaving the generation active, as when a machine wakes after its
        // lease expired.
        db.lock()
            .unwrap()
            .execute("DELETE FROM train_leases", [])
            .unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while !crate::steps::stop_requested() && std::time::Instant::now() < deadline {
            std::thread::yield_now();
        }
        seen.store(crate::steps::stop_requested(), Ordering::SeqCst);
    }));

    let steps = Steps::new(fleet.world.clock.clone());
    let activity = steps.begin(
        Kind::Verb("tip-round".into()),
        Work {
            class: Some(Class::Tip),
            ..Work::default()
        },
    );
    let entered = activity.enter();
    let result = fleet
        .local()
        .renewing_claims_every(Duration::from_millis(20))
        .verify(&fleet.linux, &pin.head);
    drop(entered);

    assert!(
        stopped_listing.load(Ordering::SeqCst),
        "listing should stop once the lease is lost: {result:?}"
    );
    let error = result.unwrap_err().to_string();
    assert!(error.contains("the train lease was lost"), "{error}");
    assert!(!activity.stop_requested());
}
