//! A hung command's ticket waits for a later tip before a worker may claim it.

use rusqlite::Connection;

use ignite_core::fakes::FakeClock;
use ignite_core::ids::{CheckName, Commit, MachineId};
use ignite_core::protocol::hub::{IncompleteReason, IncompleteReport, TipState, TipVerified};
use ignite_core::protocol::tickets::Status;
use ignite_core::traits::Clock;
use ignite_store::hub::{self, tips};

use super::super::super::Upkeep;
use super::super::super::clearing::HOLD_SECONDS;
use super::super::super::filing::UPKEEP;
use super::super::super::tests::{start, ticket};
use super::{SETTLE_SECONDS, incomplete};

/// Tip verification at one commit was still running hours after it, and its `oracle` command
/// hung after a landing had already given each Forge scenario its own deadline.
fn hung_oracle() -> IncompleteReport {
    IncompleteReport {
        check: CheckName::new("oracle:forge-dismember").unwrap(),
        machine: MachineId::new("m-2c8c786b").unwrap(),
        host: "multivac".to_owned(),
        platform: None,
        attempts: 1,
        reason: IncompleteReason::Hung,
        commit: Commit::new("fef747553c").unwrap(),
        output: "ran past its hang limit (1246 s); left: java -jar forge-harness.jar".to_owned(),
        checks: Vec::new(),
        count: 57,
        product: None,
        holds_tip: true,
    }
}

fn passes(conn: &mut Connection, clock: &FakeClock, seconds: f64) -> Vec<String> {
    let mut upkeep = Upkeep::new(None).unwrap();
    let mut closed = Vec::new();
    let mut waited = 0.0;
    while waited < seconds {
        clock.advance(600.0);
        waited += 600.0;
        closed.extend(upkeep.pass(conn, clock.now()).unwrap().tickets_closed);
    }
    closed
}

#[test]
fn a_hung_command_waits_and_closes_when_a_later_tip_verifies() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let filed = incomplete(&mut conn, UPKEEP, &hung_oracle(), clock.now()).unwrap();
    let waiting = ticket(&conn, &filed.ticket);
    assert_eq!(waiting.status, Status::Open);
    assert_eq!(
        waiting.defer_until,
        Some(clock.now().plus_seconds(SETTLE_SECONDS))
    );

    clock.advance(600.0);
    tips::seen(&conn, "e01d9d196d", clock.now()).unwrap();
    tips::verified(
        &conn,
        &TipVerified {
            commit: Commit::new("e01d9d196d").unwrap(),
            machine: MachineId::new("m-cf83bfb6").unwrap(),
            state: TipState::Verified,
            regression_passes: None,
            regression_absences: None,
            regression_listed: None,
            failed_descendant: None,
            failure: None,
        },
        clock.now(),
    )
    .unwrap();
    // The clear keeps workers off until the hold ends, past the wait the ticket was filed with.
    assert!(passes(&mut conn, &clock, 600.0).is_empty());
    let held = ticket(&conn, &filed.ticket).defer_until;
    assert!(
        held >= Some(clock.now().plus_seconds(HOLD_SECONDS - 600.0)),
        "{held:?}"
    );
    let closed = passes(&mut conn, &clock, HOLD_SECONDS);
    assert_eq!(closed, vec![filed.ticket.clone()]);
    let reason = ticket(&conn, &filed.ticket).close_reason.unwrap();
    assert!(reason.contains("tip e01d9d196d"), "{reason}");
}
