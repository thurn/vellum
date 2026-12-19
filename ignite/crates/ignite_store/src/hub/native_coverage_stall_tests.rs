//! A sweep past its repair deadline whose attempts never finish used to win every claim on its
//! host, so every other sweep there went overdue behind it. It now goes first only while its
//! attempts make progress.

use super::{apply, publish};
use crate::hub::{fleet, open_in_memory};
use ignite_core::config::Os;
use ignite_core::ids::{Commit, MachineId};
use ignite_core::protocol::hub::MachineRegister;
use ignite_core::time::Timestamp;
use ignite_core::tipround::native::{Coverage, REPAIR_AFTER_S, Request, Schedule, TURN_S};
use rusqlite::Connection;

const REPAIR: &str = "family-0";

fn now(seconds: f64) -> Timestamp {
    Timestamp::EPOCH.plus_seconds(seconds)
}

/// One host with four sweeps due every six hours, all due at once.
fn host() -> (Connection, MachineId) {
    let conn = open_in_memory().unwrap();
    let schedules: Vec<_> = (0..4)
        .map(|i| Schedule {
            family: format!("family-{i}"),
            platform: Os::Macos,
            host: Some("primary".into()),
            hours: 6,
            cloud: false,
            reserved: false,
            cpu_minutes: None,
        })
        .collect();
    publish(&conn, &schedules, now(0.)).unwrap();
    let machine = MachineId::new("m-1").unwrap();
    fleet::register(
        &conn,
        &MachineRegister {
            machine: machine.clone(),
            name: "primary".into(),
            os: Os::Macos,
            cores: 4,
            memory_mb: 4096,
            families: Vec::new(),
            version: String::new(),
        },
        now(0.),
    )
    .unwrap();
    (conn, machine)
}

fn take(conn: &mut Connection, machine: &MachineId, seconds: f64) -> Coverage {
    let claim = Request::Claim {
        master: Commit::new("aaaa").unwrap(),
        yielding: None,
    };
    apply(conn, machine, &claim, now(seconds))
        .unwrap()
        .job
        .unwrap()
}

/// A report on `job` with `passed` of `total` checks passed and no verdict unless all passed.
fn report(job: &Coverage, passed: u32, total: u32) -> Request {
    Request::Report {
        family: job.schedule.family.clone(),
        platform: job.schedule.platform,
        target: job.target.clone().unwrap(),
        attempt: job.attempt,
        passed,
        total,
        failed: None,
        failures: Vec::new(),
        incomplete: (passed < total || total == 0).then(|| "the run ended with no outcome".into()),
        missing_manifest: false,
        stopped: false,
    }
}

/// Every sweep takes a first turn. The three others pass and fall due again six hours later,
/// while the first never reports, so at its repair deadline all four are due and it alone is
/// past its deadline.
fn lapse(conn: &mut Connection, machine: &MachineId) {
    let first: Vec<_> = (0..4)
        .map(|i| take(conn, machine, f64::from(i) * 60.))
        .collect();
    assert_eq!(first[0].schedule.family, REPAIR);
    for job in &first[1..] {
        apply(conn, machine, &report(job, 2, 2), now(300.)).unwrap();
    }
}

#[test]
fn a_repair_sweep_that_never_finishes_takes_turns_with_the_other_due_sweeps() {
    let (mut conn, machine) = host();
    lapse(&mut conn, &machine);
    // Its first attempt past the deadline still goes first: the attempt before it may have
    // been cut short by the host going down.
    let mut at = REPAIR_AFTER_S;
    let mut job = take(&mut conn, &machine, at);
    assert_eq!(job.schedule.family, REPAIR);
    for round in 0..3 {
        let mut seen = std::collections::BTreeSet::new();
        for turn in 0..4 {
            // The repair sweep's attempt alternately runs out its lease without a report and
            // reports no outcome. The others find no tree for their checks.
            if job.schedule.family != REPAIR || turn % 2 == 0 {
                apply(&mut conn, &machine, &report(&job, 0, 0), now(at + 1.)).unwrap();
            }
            at += TURN_S;
            job = take(&mut conn, &machine, at);
            assert!(
                seen.insert(job.schedule.family.clone()),
                "{} claimed twice in round {round}",
                job.schedule.family
            );
        }
        assert_eq!(seen.len(), 4, "round {round} skipped a sweep");
    }
}

#[test]
fn a_repair_sweep_keeps_its_place_while_each_attempt_passes_more_checks() {
    let (mut conn, machine) = host();
    lapse(&mut conn, &machine);
    let mut at = REPAIR_AFTER_S;
    let mut job = take(&mut conn, &machine, at);
    for passed in 1..3 {
        apply(&mut conn, &machine, &report(&job, passed, 3), now(at + 1.)).unwrap();
        at += TURN_S;
        job = take(&mut conn, &machine, at);
        assert_eq!(job.schedule.family, REPAIR, "after {passed} passed");
    }
    // The same count again is no progress, so another due sweep has the next turn.
    apply(&mut conn, &machine, &report(&job, 2, 3), now(at + 1.)).unwrap();
    at += TURN_S;
    assert_ne!(take(&mut conn, &machine, at).schedule.family, REPAIR);
}

#[test]
fn a_repair_sweep_that_finds_no_spare_tree_keeps_its_place() {
    let (mut conn, machine) = host();
    lapse(&mut conn, &machine);
    let mut at = REPAIR_AFTER_S;
    let mut job = take(&mut conn, &machine, at);
    apply(&mut conn, &machine, &report(&job, 1, 3), now(at + 1.)).unwrap();
    at += TURN_S;
    job = take(&mut conn, &machine, at);
    assert_eq!(job.schedule.family, REPAIR);
    // The daemon found no spare tree, so it reports a stopped attempt with no listing.
    let Request::Report {
        family,
        platform,
        target,
        attempt,
        ..
    } = report(&job, 0, 0)
    else {
        unreachable!()
    };
    let no_tree = Request::Report {
        family,
        platform,
        target,
        attempt,
        passed: 0,
        total: 0,
        failed: None,
        failures: Vec::new(),
        incomplete: Some("no spare tree for platform checks".into()),
        missing_manifest: false,
        stopped: true,
    };
    apply(&mut conn, &machine, &no_tree, now(at + 1.)).unwrap();
    at += TURN_S;
    assert_eq!(take(&mut conn, &machine, at).schedule.family, REPAIR);
}
