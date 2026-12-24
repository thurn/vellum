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
    // Once the round has claimed the generation and starts the family's batches, upkeep moves
    // the train to the next generation on the same head.
    let db = fleet.db.clone();
    let machine = fleet.linux.machine.clone();
    let recut_pin = pin.clone();
    world.work.before_batches.lock().unwrap().insert(
        "unit".into(),
        Arc::new(move || {
            let mut conn = db.lock().unwrap();
            let tx = conn.transaction().unwrap();
            switch_offs::recut(&tx, &recut_pin, &machine, "a recut", NOW).unwrap();
            tx.commit().unwrap();
        }),
    );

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
    // Upkeep recuts the train once the round has claimed the generation and starts its batches.
    let (db, machine, recut_pin) = (fleet.db.clone(), fleet.linux.machine.clone(), pin.clone());
    let once = std::sync::atomic::AtomicBool::new(false);
    world.work.before_batches.lock().unwrap().insert(
        "unit".into(),
        Arc::new(move || {
            if once.swap(true, Ordering::SeqCst) {
                return;
            }
            let mut conn = db.lock().unwrap();
            let tx = conn.transaction().unwrap();
            switch_offs::recut(&tx, &recut_pin, &machine, "a recut", NOW).unwrap();
            tx.commit().unwrap();
        }),
    );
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
