//! A sweep of a shipped commit can finish long after a fix lands.

use ignite_core::ids::{Commit, InputHash, RecordId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{
    IncompleteReason, IncompleteReport, NewResult, ResultCost, ResultKey,
};
use ignite_core::protocol::tickets::Status;
use ignite_core::tipround::shared::train::VERDICT_BOUND_HOURS;
use ignite_core::traits::Clock;
use ignite_store::hub::{self, results, tickets};

use super::{
    Change, HOLD_SECONDS, SETTLE_SECONDS, UPKEEP, incomplete, passes, report, start, ticket,
};

fn sweep() -> IncompleteReport {
    let mut batch = report("ui:board", IncompleteReason::Unreported, "unknown scene");
    batch.attempts = 3;
    batch.count = 914;
    batch
}

#[test]
fn a_later_sweep_can_clear_a_batch_before_dispatch_even_after_the_first_hour() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let mut batch = sweep();
    let id = incomplete(&mut conn, UPKEEP, &batch, clock.now())
        .unwrap()
        .ticket;
    clock.advance(SETTLE_SECONDS);
    assert!(passes(&mut conn, &clock, 600.0).is_empty());
    assert!(ticket(&conn, &id).defer_until > Some(clock.now()));
    let result = NewResult {
        key: ResultKey {
            check: batch.check.clone(),
            hash: InputHash::new("a".repeat(64)).unwrap(),
            platform: None,
        },
        outcome: Outcome::Pass,
        machine: batch.machine.clone(),
        record: RecordId(1),
        output: None,
        tail: None,
        cost: ResultCost::default(),
        areas: Vec::new(),
        stage: None,
    };
    results::store(&mut conn, &[result], clock.now()).unwrap();
    assert_eq!(
        passes(&mut conn, &clock, HOLD_SECONDS + 600.0),
        vec![id.clone()]
    );

    batch.commit = Commit::new("dedede").unwrap();
    let again = incomplete(&mut conn, UPKEEP, &batch, clock.now()).unwrap();
    assert_eq!(again.change, Change::Reopened);
    assert_eq!(again.ticket, id);
    let bound = VERDICT_BOUND_HOURS * 3600.0;
    assert_eq!(
        ticket(&conn, &id).defer_until,
        Some(clock.now().plus_seconds(bound))
    );
    clock.advance(bound);
    passes(&mut conn, &clock, 600.0);
    assert!(
        tickets::ready(&conn, clock.now())
            .unwrap()
            .iter()
            .any(|ready| ready.as_str() == id)
    );
}

#[test]
fn a_batch_that_now_blocks_a_tip_gets_the_shorter_wait() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let mut batch = sweep();
    let id = incomplete(&mut conn, UPKEEP, &batch, clock.now())
        .unwrap()
        .ticket;
    clock.advance(600.0);
    batch.holds_tip = true;
    let held = incomplete(&mut conn, UPKEEP, &batch, clock.now()).unwrap();
    assert_eq!(held.ticket, id);
    let blocker = ticket(&conn, &id);
    assert_eq!(blocker.status, Status::Open);
    assert_eq!(
        blocker.defer_until,
        Some(clock.now().plus_seconds(SETTLE_SECONDS))
    );
}
