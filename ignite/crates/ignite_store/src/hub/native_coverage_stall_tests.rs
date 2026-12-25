//! A sweep past its repair deadline whose attempts never finish used to win every claim on its
//! host, so every other sweep there went overdue behind it. It now goes first only while its
//! attempts make progress.

use super::{apply, publish};
use crate::hub::{fleet, open_in_memory};
use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, MachineId};
use ignite_core::protocol::hub::MachineRegister;
use ignite_core::time::Timestamp;
use ignite_core::tipround::native::{Blocker, Coverage, REPAIR_AFTER_S, Request, Schedule, TURN_S};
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
        found: 0,
        total,
        failed: None,
        failures: Vec::new(),
        incomplete: (passed < total || total == 0).then(|| "the run ended with no outcome".into()),
        blocked: None,
        missing_manifest: false,
        stopped: false,
        repaired: false,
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

/// A failed check is a verdict, so the attempt counts as progress, but another turn cannot make
/// the check pass. The sweep used to win every claim until a fix reached master.
#[test]
fn a_repair_sweep_with_a_failing_check_takes_turns_with_the_other_due_sweeps() {
    let (mut conn, machine) = host();
    lapse(&mut conn, &machine);
    let mut at = REPAIR_AFTER_S;
    let mut job = take(&mut conn, &machine, at);
    for round in 0..3 {
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..4 {
            let mut ended = report(&job, 1, 3);
            if job.schedule.family == REPAIR
                && let Request::Report { failed, .. } = &mut ended
            {
                *failed = Some(CheckName::new(format!("{REPAIR}:broken")).unwrap());
            }
            apply(&mut conn, &machine, &ended, now(at + 1.)).unwrap();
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
    apply(&mut conn, &machine, &denied(&job), now(at + 1.)).unwrap();
    at += TURN_S;
    assert_eq!(take(&mut conn, &machine, at).schedule.family, REPAIR);
}

/// Before its repair deadline a refused sweep used to go behind every other due sweep, so
/// refusals alone could keep a daily sweep from its turns until it was a day overdue.
#[test]
fn a_refused_sweep_keeps_its_turn_while_the_others_ask_for_a_tree() {
    let (mut conn, machine) = host();
    let first = take(&mut conn, &machine, 1.);
    apply(&mut conn, &machine, &denied(&first), now(2.)).unwrap();
    // The other sweeps ask before it does again, and two of them find a tree.
    for (at, runs) in [(62., true), (122., false), (182., true)] {
        let other = take(&mut conn, &machine, at);
        assert_ne!(other.schedule.family, first.schedule.family);
        let ended = if runs {
            report(&other, 1, 3)
        } else {
            denied(&other)
        };
        apply(&mut conn, &machine, &ended, now(at + 1.)).unwrap();
    }
    // It goes ahead of the two that have had a turn.
    let again = take(&mut conn, &machine, 600.);
    assert_eq!(again.schedule.family, first.schedule.family);
}

/// The repair sweep fails a check and the three others then have a turn each, so it is next.
fn failed_and_next(conn: &mut Connection, machine: &MachineId) -> (f64, Coverage) {
    lapse(conn, machine);
    let mut at = REPAIR_AFTER_S;
    for turn in 0..4 {
        let job = take(conn, machine, at);
        assert_eq!(job.schedule.family == REPAIR, turn == 0);
        let mut ended = report(&job, 1, 3);
        if turn == 0
            && let Request::Report { failed, .. } = &mut ended
        {
            *failed = Some(CheckName::new(format!("{REPAIR}:broken")).unwrap());
        }
        apply(conn, machine, &ended, now(at + 1.)).unwrap();
        at += TURN_S;
    }
    let job = take(conn, machine, at);
    assert_eq!(job.schedule.family, REPAIR);
    (at, job)
}

/// Being refused a tree used to count as a turn, so a sweep that takes ordinary turns went
/// behind every other due sweep without having run.
#[test]
fn a_failing_repair_sweep_that_finds_no_spare_tree_keeps_its_turn() {
    let (mut conn, machine) = host();
    let (at, job) = failed_and_next(&mut conn, &machine);
    apply(&mut conn, &machine, &denied(&job), now(at + 1.)).unwrap();
    let again = take(&mut conn, &machine, at + 61.);
    assert_eq!(again.schedule.family, REPAIR);
    // A turn that ran does count.
    apply(&mut conn, &machine, &report(&again, 1, 3), now(at + 62.)).unwrap();
    assert_ne!(
        take(&mut conn, &machine, at + TURN_S).schedule.family,
        REPAIR
    );
}

/// A long matrix needs several turns, so it cannot wait for a full pass to show its repair.
#[test]
fn a_repair_sweep_goes_first_again_once_its_failing_check_passes() {
    let (mut conn, machine) = host();
    let (at, job) = failed_and_next(&mut conn, &machine);
    assert!(job.failing());
    let mut ended = report(&job, 2, 3);
    if let Request::Report {
        stopped, repaired, ..
    } = &mut ended
    {
        (*stopped, *repaired) = (true, true);
    }
    apply(&mut conn, &machine, &ended, now(at + 1.)).unwrap();
    let next = take(&mut conn, &machine, at + TURN_S);
    assert_eq!(next.schedule.family, REPAIR);
    assert!(!next.failing());
}

fn denied(job: &Coverage) -> Request {
    let mut busy = report(job, 0, 0);
    if let Request::Report {
        blocked,
        stopped,
        incomplete,
        ..
    } = &mut busy
    {
        *blocked = Some(Blocker::NoTree);
        *stopped = true;
        *incomplete = Some("no spare tree for platform checks".into());
    }
    busy
}

/// A busy tree should not repeat a failed build's long backoff or hide the evidence
/// that this pin is stuck. The repair must start with its own inventory.
#[test]
fn a_tree_denial_between_a_stuck_build_and_a_repair_preserves_the_pin_evidence() {
    use super::tests::{claim, setup};
    let (mut conn, machine, _) = setup();
    let mut at = now(REPAIR_AFTER_S);
    let mut job = take(&mut conn, &machine, REPAIR_AFTER_S);
    apply(&mut conn, &machine, &report(&job, 3, 5), at).unwrap();
    let measured = Some(at);
    for wait in [300., 600.] {
        at = at.plus_seconds(300.);
        job = apply(&mut conn, &machine, &claim("aaaa"), at)
            .unwrap()
            .job
            .unwrap();
        assert_eq!((job.passed, job.total, job.measured), (3, 5, measured));
        let mut failed = report(&job, 0, 0);
        if let Request::Report { blocked, .. } = &mut failed {
            *blocked = Some(Blocker::Build);
        }
        apply(&mut conn, &machine, &failed, at).unwrap();
        let row = super::active(&conn).unwrap().pop().unwrap();
        assert_eq!(row.next_try, at.plus_seconds(wait));
    }
    at = at.plus_seconds(600.);
    let busy = apply(&mut conn, &machine, &claim("aaaa"), at)
        .unwrap()
        .job
        .unwrap();
    assert_eq!((busy.passed, busy.total, busy.measured), (3, 5, measured));
    apply(&mut conn, &machine, &denied(&busy), at).unwrap();
    let row = super::active(&conn).unwrap().pop().unwrap();
    assert_eq!(row.stuck_streak, 2);
    assert_eq!(row.next_try, at.plus_seconds(60.));
    assert_eq!((row.passed, row.total, row.measured), (3, 5, measured));
    assert!(
        apply(&mut conn, &machine, &claim("bbbb"), at.plus_seconds(59.))
            .unwrap()
            .job
            .is_none()
    );
    at = row.next_try;
    let fresh = apply(&mut conn, &machine, &claim("bbbb"), at)
        .unwrap()
        .job
        .unwrap();
    assert_eq!(fresh.target, Some(Commit::new("bbbb").unwrap()));
    assert_eq!(fresh.due, job.due);
    assert_eq!((fresh.passed, fresh.total, fresh.measured), (0, 0, None));
    assert_eq!(fresh.verified, None);
    assert!(apply(&mut conn, &machine, &report(&busy, 5, 5), at).is_err());
    apply(&mut conn, &machine, &report(&fresh, 2, 2), at).unwrap();
    let passed = super::active(&conn).unwrap().pop().unwrap();
    assert_eq!(passed.verified, fresh.target);
    assert_eq!(
        (passed.passed, passed.total, passed.stuck_streak),
        (2, 2, 0)
    );
}
