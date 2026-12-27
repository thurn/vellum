//! A claim whose machine reports a verb running for the ticket, such as a `land` its session
//! stopped waiting on, is kept however long the session has run no command of its own. So is the
//! claim of a local worker whose transcript is still growing.

use ignite_core::config::Os;
use ignite_core::protocol::hub::{Heartbeat, MachineRegister, WorkerRole, WorkerState};
use ignite_core::protocol::machine_state::TicketOperation;
use ignite_core::protocol::tickets::Status;
use ignite_core::time::Timestamp;
use ignite_core::traits::Clock;
use ignite_store::hub;

use super::Upkeep;
use super::stuck_tests::{assert_quiet, held_by_s1, set_worker, stops};
use super::tests::{start, ticket};

fn register(conn: &rusqlite::Connection, now: Timestamp) {
    let machine = MachineRegister {
        machine: "m-1".parse().unwrap(),
        name: "test machine".to_owned(),
        os: Os::Macos,
        cores: 16,
        memory_mb: 16_384,
        families: Vec::new(),
        version: "v".to_owned(),
    };
    hub::fleet::register(conn, &machine, now).unwrap();
}

/// A heartbeat from `m-1`. With `idle_worker`, session `s-1` is a CLI worker the daemon
/// reports idle; without it, `s-1` is a desktop session, which has no worker row.
fn beat(ticket: &str, land_since: Option<Timestamp>, idle_worker: bool) -> Heartbeat {
    Heartbeat {
        booted_at: None,
        toolchains: None,
        tip_activity: None,
        tip_rounds_without_verdict: None,
        machine: "m-1".parse().unwrap(),
        version: "v".to_owned(),
        workers: idle_worker
            .then(|| WorkerState {
                session: "s-1".parse().unwrap(),
                app: "claude".to_owned(),
                role: WorkerRole::Worker,
                state: "idle".to_owned(),
                ticket: Some(ticket.parse().unwrap()),
                files: Vec::new(),
                command: None,
                command_since: None,
                command_running: false,
            })
            .into_iter()
            .collect(),
        cli_apps: Vec::new(),
        families: None,
        sample: None,
        capacity: None,
        tree_volumes: None,
        operations: land_since
            .map(|started| TicketOperation {
                ticket: ticket.parse().unwrap(),
                verb: "land".to_owned(),
                started,
            })
            .into_iter()
            .collect(),
    }
}

/// On 2026-12-13 the hub released a ticket as idle while its session's `ignite land` had run
/// for 34 minutes, and the land kept running for a ticket no session held. A running land
/// keeps the claim, whether the session is a desktop one past six hours or an idle CLI worker,
/// and the claim is stale again once the land ends or the machine stops reporting.
#[test]
fn a_running_land_keeps_the_claim_of_a_session_with_no_recent_command() {
    for idle_worker in [false, true] {
        for after in ["land ended", "machine silent"] {
            let clock = start();
            let mut conn = hub::open_in_memory().unwrap();
            let mut upkeep = Upkeep::new(None).unwrap();
            let held = held_by_s1(&mut conn, clock.now());
            clock.advance(5.5 * 3_600.0);
            let land = clock.now();
            register(&conn, land);
            for _ in 0..8 {
                clock.advance(10.0 * 60.0);
                hub::fleet::heartbeat(
                    &mut conn,
                    &beat(&held, Some(land), idle_worker),
                    clock.now(),
                )
                .unwrap();
                assert_quiet(&upkeep.pass(&mut conn, clock.now()).unwrap());
                assert!(
                    stops(&conn).is_empty(),
                    "idle worker {idle_worker}, {after}"
                );
            }
            assert_eq!(ticket(&conn, &held).status, Status::InProgress);

            match after {
                "land ended" => {
                    hub::fleet::heartbeat(&mut conn, &beat(&held, None, idle_worker), clock.now())
                        .unwrap();
                    clock.advance(60.0);
                }
                _ => clock.advance(31.0 * 60.0),
            }
            // A silent machine also gets a "stopped reporting" ticket, which is not this rule's.
            let report = upkeep.pass(&mut conn, clock.now()).unwrap();
            assert!(report.released_claims.is_empty(), "{report:?}");
            let ordered = stops(&conn);
            assert_eq!(ordered.len(), 1, "idle worker {idle_worker}, {after}");
            assert_eq!(ordered[0].ticket.as_str(), held);
        }
    }
}

/// Records a batch of the nightly audit `ticket` holds on `m-1`, started at `at` and finished
/// at `finished`, if it has.
fn batch(conn: &rusqlite::Connection, ticket: &str, at: Timestamp, finished: Option<Timestamp>) {
    conn.execute(
        "INSERT INTO audit_runs (machine, assigned_at, commit_sha, lane, family, ticket,
             finished_at, cpu_s, outcome)
         VALUES ('m-1', ?1, 'abc', 1, 'oracle-generated', ?2, ?3, ?4, ?5)",
        rusqlite::params![
            at.to_string(),
            ticket,
            finished.map(|f| f.to_string()),
            finished.map(|_| 2_000.0),
            finished.map(|_| "pass"),
        ],
    )
    .unwrap();
}

/// On 2026-12-16 the hub stopped the cloud session running the nightly `oracle-generated`
/// audit as inactive after six hours: one `ignite audit --nightly` command runs for 75 minutes
/// and sends no command record until it ends. Batches the session starts and finishes keep the
/// claim, and once they stop for over an hour the claim is stale again.
#[test]
fn nightly_audit_batches_keep_the_claim_of_a_session_with_no_recent_command() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let mut upkeep = Upkeep::new(None).unwrap();
    let held = held_by_s1(&mut conn, clock.now());
    clock.advance(5.5 * 3_600.0);
    for _ in 0..4 {
        let started = clock.now();
        clock.advance(28.0 * 60.0);
        batch(&conn, &held, started, Some(clock.now()));
        assert_quiet(&upkeep.pass(&mut conn, clock.now()).unwrap());
        assert!(stops(&conn).is_empty());
    }
    // A batch still running 50 minutes after it started keeps the claim too.
    batch(&conn, &held, clock.now(), None);
    clock.advance(50.0 * 60.0);
    assert_quiet(&upkeep.pass(&mut conn, clock.now()).unwrap());
    assert!(stops(&conn).is_empty());

    clock.advance(11.0 * 60.0);
    assert_quiet(&upkeep.pass(&mut conn, clock.now()).unwrap());
    let ordered = stops(&conn);
    assert_eq!(ordered.len(), 1);
    assert_eq!(ordered[0].ticket.as_str(), held);
}

/// On 2026-12-23 the hub stopped a local worker that had worked for 6.4 hours, while it waited
/// for a long command that does not go through Ignite and so leaves no command record. A
/// transcript line from the last 30 minutes keeps the claim, and a worker that has sent neither
/// is still stopped.
#[test]
fn a_transcript_line_keeps_the_claim_of_a_local_worker_with_no_recent_command() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let mut upkeep = Upkeep::new(None).unwrap();
    let held = held_by_s1(&mut conn, clock.now());
    set_worker(&conn, &held, "working", clock.now());
    clock.advance(6.0 * 3_600.0 + 60.0);
    conn.execute(
        "INSERT INTO transcript_lines (machine, session, ticket, turn, line_index, kind, text,
                                       at, stored_at)
         VALUES ('m-1', 's-1', ?1, 1, 0, 'tool', 'a long count', ?2, ?2)",
        rusqlite::params![held, clock.now().plus_seconds(-600.0).to_string()],
    )
    .unwrap();
    assert_quiet(&upkeep.pass(&mut conn, clock.now()).unwrap());
    assert!(stops(&conn).is_empty());
    assert_eq!(ticket(&conn, &held).status, Status::InProgress);

    // The line is now 31 minutes old, and nothing has followed it.
    clock.advance(21.0 * 60.0);
    assert_quiet(&upkeep.pass(&mut conn, clock.now()).unwrap());
    let ordered = stops(&conn);
    assert_eq!(ordered.len(), 1);
    assert_eq!(ordered[0].ticket.as_str(), held);
    let reason = &ordered[0].reason;
    assert!(
        reason.contains("no command through Ignite and no transcript line"),
        "{reason}"
    );
}
