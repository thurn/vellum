//! The stall ticket for an overdue native sweep: it says why the sweep did not finish, and a
//! worker who closes it on a fix that did not work does not silence it.

use ignite_core::config::Os;
use ignite_core::ids::{Commit, MachineId};
use ignite_core::protocol::tickets::{BatchRequest, Operation, Status};
use ignite_core::time::Timestamp;
use ignite_core::tipround::native::{Request, STALL_GRACE_S, Schedule};
use ignite_core::tipround::shared::Policy;
use ignite_store::hub::{
    batch, candidate_round, open_in_memory, tickets, tip_coverage::native as coverage,
};
use rusqlite::Connection;

use super::file;
use crate::upkeep::filing::Change;

const DAY: f64 = 86_400.0;

/// A hub with one daily `ios` sweep on macOS, assigned to `jarvis`, published at the epoch.
fn hub() -> Connection {
    let conn = open_in_memory().unwrap();
    let mut policy = Policy::default();
    policy.candidate.enabled = true;
    let schedule = Schedule {
        cloud: false,
        reserved: false,
        family: "ios".into(),
        platform: Os::Macos,
        host: Some("jarvis".into()),
        hours: 24,
        cpu_minutes: Some(30.0.try_into().unwrap()),
    };
    candidate_round::publish_schedules(&conn, &policy, &[schedule], Timestamp::EPOCH).unwrap();
    conn
}

/// Registers `jarvis` with a heartbeat at `seen`.
fn jarvis(conn: &Connection, seen: Timestamp) {
    conn.execute(
        "INSERT OR REPLACE INTO machines (id, name, os, cores, memory_mb, families, version,
                                          last_seen)
         VALUES ('m-j', 'jarvis', 'macos', 8, 16384, '[]', 'abc1234', ?1)",
        [seen.to_string()],
    )
    .unwrap();
}

/// `jarvis` claims the sweep at `now` and, a turn later, reports it unfinished with
/// `incomplete`.
fn attempt(conn: &mut Connection, now: Timestamp, incomplete: &str) {
    let machine = MachineId::new("m-j").unwrap();
    let master = Commit::new("a".repeat(40)).unwrap();
    let job = coverage::apply(
        conn,
        &machine,
        &Request::Claim {
            master: master.clone(),
            yielding: None,
        },
        now,
    )
    .unwrap()
    .job
    .expect("the overdue sweep is offered");
    coverage::apply(
        conn,
        &machine,
        &Request::Report {
            family: "ios".into(),
            platform: Os::Macos,
            target: master,
            attempt: job.attempt,
            passed: 3,
            found: 0,
            total: 10,
            failed: None,
            failures: Vec::new(),
            incomplete: Some(incomplete.into()),
            blocked: None,
            missing_manifest: false,
            stopped: false,
            repaired: false,
        },
        now.plus_seconds(1800.0),
    )
    .unwrap();
}

fn close_as_worker(conn: &mut Connection, id: &str, now: Timestamp) {
    batch::apply(
        conn,
        &BatchRequest {
            preconditions: Vec::new(),
            ops: vec![Operation::Close {
                id: id.to_owned(),
                reason: "Fixed: the sweep now runs past its turn".into(),
                include_ready: false,
            }],
        },
        "cli-worker",
        "m-j",
        now,
    )
    .unwrap();
}

/// On three hosts, workers closed each sweep's stall ticket citing a fix, the sweeps stayed
/// overdue, and the hub never filed again, because the sweep's deadline (its evidence) did not
/// change and the closed ticket already held it.
#[test]
fn a_stall_a_worker_closed_is_filed_again_once_the_grace_period_passes() {
    let mut conn = hub();
    let overdue = Timestamp::EPOCH.plus_seconds(DAY);
    let filed = file(&mut conn, overdue).unwrap();
    assert_eq!(filed.len(), 1);
    let id = filed[0].ticket.clone();
    let closed = overdue.plus_seconds(600.0);
    close_as_worker(&mut conn, &id, closed);

    // The fix gets a turn and two hours to make the sweep pass.
    let waiting = file(&mut conn, closed.plus_seconds(STALL_GRACE_S - 60.0)).unwrap();
    assert!(waiting.is_empty(), "{:?}", waiting[0].change);
    let ticket = tickets::load(&conn, &id).unwrap().unwrap();
    assert_eq!(ticket.status, Status::Closed);

    let returned = file(&mut conn, closed.plus_seconds(STALL_GRACE_S)).unwrap();
    assert_eq!(returned.len(), 1);
    assert_eq!(returned[0].ticket, id);
    assert_eq!(returned[0].change, Change::Reopened);
    let ticket = tickets::load(&conn, &id).unwrap().unwrap();
    assert_ne!(ticket.status, Status::Closed);

    // While it is open again, a lasting stall adds nothing on each pass.
    let later = file(&mut conn, closed.plus_seconds(2.0 * STALL_GRACE_S)).unwrap();
    assert_eq!(later[0].change, Change::Unchanged);

    // A second close on a fix that did not work comes back the same way.
    let second = closed.plus_seconds(3.0 * STALL_GRACE_S);
    close_as_worker(&mut conn, &id, second);
    let again = file(&mut conn, second.plus_seconds(STALL_GRACE_S)).unwrap();
    assert_eq!(again[0].ticket, id);
    assert_eq!(again[0].change, Change::Reopened);
}

/// The frame-limits sweep on jarvis was killed by its hang limit on every run while jarvis was
/// online, and the ticket said only that the suite had incomplete checks and to restore the
/// host.
#[test]
fn a_stall_on_an_online_host_says_the_check_was_killed_as_hung() {
    let mut conn = hub();
    let start = Timestamp::EPOCH.plus_seconds(DAY);
    jarvis(&conn, start);
    attempt(
        &mut conn,
        start,
        "`ios:frames` was killed: hung: ended at its hang limit after 900 s",
    );
    let now = start.plus_seconds(1900.0);
    jarvis(&conn, now);
    let filed = file(&mut conn, now).unwrap();
    let ticket = tickets::load(&conn, &filed[0].ticket).unwrap().unwrap();
    let body = ticket.body;
    for text in [
        "The latest attempt did not finish: `ios:frames` was killed: hung: ended at its hang \
         limit after 900 s.",
        "It got 30 minutes of native time in the last 24 hours, against its share of 30 CPU \
         minutes.",
        "The host jarvis is online",
    ] {
        assert!(body.contains(text), "missing {text} in {body}");
    }
    assert!(!body.contains("Restore the host"), "{body}");
}

/// A sweep whose attempts are only ever stopped at the end of their turns, or never start, is
/// short of native time, and its ticket says how much it got.
#[test]
fn a_starved_stall_says_how_much_native_time_it_got() {
    let mut conn = hub();
    let filed = file(&mut conn, Timestamp::EPOCH.plus_seconds(DAY)).unwrap();
    let ticket = tickets::load(&conn, &filed[0].ticket).unwrap().unwrap();
    let body = ticket.body;
    for text in [
        "No attempt hung, failed or failed to start, so the sweep is short of native time. It \
         got 0 minutes",
        "Restore the host or its capacity",
    ] {
        assert!(body.contains(text), "missing {text} in {body}");
    }
}
