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
