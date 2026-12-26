use super::*;
use crate::hub::{fleet, open_in_memory};
use ignite_core::{config::Os, ids::Commit, protocol::hub::MachineRegister};

pub(super) fn now(seconds: f64) -> Timestamp {
    Timestamp::EPOCH.plus_seconds(seconds)
}
pub(super) fn schedule() -> Schedule {
    Schedule {
        cloud: false,
        reserved: false,
        family: "ios".into(),
        host: Some("primary".into()),
        platform: Os::Macos,
        hours: 6,
        cpu_minutes: None,
    }
}
pub(super) fn claim(master: &str) -> Request {
    Request::Claim {
        master: Commit::new(master).unwrap(),
        yielding: None,
    }
}
pub(super) fn report(job: &Coverage, passed: u32) -> Request {
    Request::Report {
        family: job.schedule.family.clone(),
        platform: job.schedule.platform,
        target: job.target.clone().unwrap(),
        attempt: job.attempt,
        passed,
        found: 0,
        total: 2,
        failed: None,
        incomplete: None,
        failures: Vec::new(),
        blocked: None,
        missing_manifest: false,
        stopped: false,
        repaired: false,
        cursor: None,
        cpu_ms: 0,
        cleared: Vec::new(),
        finished: false,
    }
}
pub(super) fn setup() -> (Connection, MachineId, MachineId) {
    setup_with(open_in_memory().unwrap())
}
fn setup_with(conn: Connection) -> (Connection, MachineId, MachineId) {
    publish(&conn, &[schedule()], now(0.0)).unwrap();
    let host = MachineId::new("m-1").unwrap();
    let peer = MachineId::new("m-2").unwrap();
    for (id, name) in [(&host, "primary"), (&peer, "other")] {
        fleet::register(
            &conn,
            &MachineRegister {
                machine: id.clone(),
                name: name.into(),
                os: Os::Macos,
                cores: 4,
                memory_mb: 4096,
                families: Vec::new(),
                version: String::new(),
            },
            now(0.0),
        )
        .unwrap();
    }
    (conn, host, peer)
}

fn publish_families(conn: &Connection, count: usize) {
    let schedules: Vec<_> = (0..count)
        .map(|i| Schedule {
            family: format!("family-{i}"),
            ..schedule()
        })
        .collect();
    publish(conn, &schedules, now(0.0)).unwrap();
}

#[test]
fn equally_due_sweeps_take_turns_without_a_spare_tree_then_verify_their_pins_once() {
    use ignite_core::tipround::native::RESERVE_AFTER_S;
    use std::collections::{BTreeMap, BTreeSet};

    let (mut conn, host, _) = setup();
    publish_families(&conn, 10);
    let mut first = BTreeMap::new();
    // The daemon claims one sweep per minute. All ten qualify for
    // the reserve on their second turn, before any tree is free.
    for round in 0..4 {
        let mut seen = BTreeSet::new();
        for slot in 0..10 {
            let minute = round * 10 + slot;
            let at = now(RESERVE_AFTER_S + f64::from(minute - 10) * 60.0);
            let master = format!("{minute:04x}");
            let reply = apply(&mut conn, &host, &claim(&master), at).unwrap();
            assert_eq!(reply.reserve, round > 0);
            let job = reply.job.unwrap();
            let family = &job.schedule.family;
            assert!(
                seen.insert(family.clone()),
                "{family} repeated in round {round}"
            );
            assert_eq!(job.due, now(0.0));
            assert_eq!(job.verified, None);
            if round == 0 {
                // Each later sweep shares the first one's pin (see `shared_pin`).
                assert_eq!(job.target.as_ref().unwrap().as_str(), "0000");
                first.insert(family.clone(), job.clone());
            } else {
                let original = &first[family];
                assert_eq!(job.target, original.target);
                assert_eq!(job.started, original.started);
                assert!(apply(&mut conn, &host, &report(original, 2), at).is_err());
            }
            if round < 3 {
                let mut unavailable = report(&job, 0);
                if let Request::Report {
                    total, incomplete, ..
                } = &mut unavailable
                {
                    *total = 0;
                    *incomplete = Some("no spare tree for platform checks".into());
                }
                apply(&mut conn, &host, &unavailable, at).unwrap();
            } else {
                apply(&mut conn, &host, &report(&job, 2), at).unwrap();
            }
        }
    }
    for row in active(&conn).unwrap() {
        assert_eq!(
            row.verified,
            first.remove(&row.schedule.family).unwrap().target
        );
    }
    assert!(first.is_empty());
}

#[test]
fn equally_due_sweeps_take_turns_when_leases_expire_without_reports() {
    let (mut conn, host, _) = setup();
    publish_families(&conn, 2);
    let mut take = |seconds| {
        apply(&mut conn, &host, &claim("aaaa"), now(seconds))
            .unwrap()
            .job
    };
    let first = take(0.0).unwrap();
    let second = take(60.0).unwrap();
    assert_ne!(first.schedule, second.schedule);
    assert!(take(1799.0).is_none());
    assert_eq!(take(1800.0).unwrap().schedule, first.schedule);
    // Both leases have expired. The second family has waited longer.
    let retry = take(3600.0).unwrap();
    assert_eq!(retry.schedule, second.schedule);
    assert!(apply(&mut conn, &host, &report(&second, 2), now(3601.0)).is_err());
    apply(&mut conn, &host, &report(&retry, 2), now(3602.0)).unwrap();
}

/// A large matrix due first and interrupted on its pin used to win every claim against
/// daily sweeps due later. Due sweeps now take turns, oldest turn first, and the matrix
/// keeps its pin and its deadline while it waits.
#[test]
fn an_interrupted_early_matrix_takes_turns_with_later_daily_deadlines() {
    let (mut conn, host, _) = setup();
    let daily = |family: &str| Schedule {
        family: family.into(),
        hours: 24,
        ..schedule()
    };
    let yielding = |family: &str| Request::Claim {
        master: Commit::new("bbbb").unwrap(),
        yielding: Some(family.into()),
    };
    let matrix = apply(&mut conn, &host, &claim("aaaa"), now(0.))
        .unwrap()
        .job
        .unwrap();
    // Alone, a running sweep keeps its turn: its own family is never offered.
    assert!(
        apply(&mut conn, &host, &yielding("ios"), now(1800.))
            .unwrap()
            .job
            .is_none()
    );
    // Published one at a time, so both are due now rather than spread over the day.
    let all = [schedule(), daily("nightly-a"), daily("nightly-b")];
    publish(&conn, &all[..2], now(3000.)).unwrap();
    publish(&conn, &all, now(3000.)).unwrap();
    let interrupt = |conn: &mut Connection, job: &Coverage, seconds: f64| {
        let mut stopped = report(job, 1);
        if let Request::Report { incomplete, .. } = &mut stopped {
            *incomplete = Some("native sweep stopped".into());
        }
        apply(conn, &host, &stopped, now(seconds)).unwrap();
    };
    let take = |conn: &mut Connection, request: &Request, seconds: f64| {
        apply(conn, &host, request, now(seconds))
            .unwrap()
            .job
            .unwrap()
    };
    let mut order = Vec::new();
    let mut running = matrix.clone();
    for turn in 0..3 {
        let at = 3000. + f64::from(turn) * 1800.;
        let next = take(&mut conn, &yielding(&running.schedule.family), at);
        interrupt(&mut conn, &running, at + 1.);
        order.push(next.schedule.family.clone());
        running = next;
    }
    assert_eq!(order, ["nightly-a", "nightly-b", "ios"]);
    assert_eq!(running.target, matrix.target);
    assert_eq!((running.due, running.started), (now(0.), matrix.started));
    assert!(apply(&mut conn, &host, &report(&matrix, 2), now(9000.)).is_err());
    apply(&mut conn, &host, &report(&running, 2), now(9001.)).unwrap();
    for (family, at) in [("nightly-a", 9400.), ("nightly-b", 9402.)] {
        let job = take(&mut conn, &claim("cccc"), at);
        assert_eq!(job.schedule.family, family);
        apply(&mut conn, &host, &report(&job, 2), now(at + 1.)).unwrap();
    }
    // The daily sweeps were first pinned within two hours of the matrix's pin, so they
    // share it rather than pin `bbbb` (see `shared_pin`).
    for row in active(&conn).unwrap() {
        assert_eq!(row.verified.unwrap().as_str(), "aaaa");
        assert!(row.failure.is_none() && row.due > now(9000.));
    }
}

#[test]
fn a_retry_keeps_its_master_and_rejects_old_or_foreign_reports() {
    let (mut conn, host, peer) = setup();
    assert!(
        apply(&mut conn, &peer, &claim("aaaa"), now(1.0))
            .unwrap()
            .job
            .is_none()
    );
    let first = apply(&mut conn, &host, &claim("aaaa"), now(2.0))
        .unwrap()
        .job
        .unwrap();
    assert!(apply(&mut conn, &peer, &report(&first, 2), now(3.0)).is_err());
    apply(&mut conn, &host, &report(&first, 1), now(4.0)).unwrap();
    assert!(apply(&mut conn, &host, &report(&first, 2), now(5.0)).is_err());
    publish(&conn, &[schedule()], now(6.0)).unwrap();
    let row = active(&conn).unwrap().pop().unwrap();
    assert_eq!(row.verified, None);
    assert_eq!((row.passed, row.total), (1, 2));
    let retry = apply(&mut conn, &host, &claim("bbbb"), now(304.0))
        .unwrap()
        .job
        .unwrap();
    assert_eq!(first.target, retry.target);
    // A pin lasts two hours, so that a sweep resumed soon after a stop finds its products built.
    let next = apply(&mut conn, &host, &claim("cccc"), now(21600.0)).unwrap();
    assert!(next.reserve);
    let next = next.job.unwrap();
    assert_eq!(next.target.as_ref().unwrap().as_str(), "cccc");
    assert!(apply(&mut conn, &host, &report(&retry, 2), now(21601.0)).is_err());
    apply(&mut conn, &host, &report(&next, 2), now(21602.0)).unwrap();
    assert!(
        apply(&mut conn, &host, &claim("dddd"), now(43201.0))
            .unwrap()
            .job
            .is_none()
    );
    let later = apply(&mut conn, &host, &claim("dddd"), now(43202.0))
        .unwrap()
        .job
        .unwrap();
    assert_eq!(later.verified, next.target);
    assert_eq!(later.target.unwrap().as_str(), "dddd");
}
#[test]
fn a_restart_and_shorter_retries_keep_progress_but_cannot_complete_the_pin() {
    let path =
        ignite_core::test_files::temp_dir().join(format!("native-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let (mut conn, host, _) = setup_with(crate::hub::open(&path).unwrap());
    let take = |conn: &mut Connection, at| {
        apply(conn, &host, &claim("aaaa"), now(at))
            .unwrap()
            .job
            .unwrap()
    };
    let first = take(&mut conn, 0.);
    let mut interrupted = report(&first, 1);
    if let Request::Report { incomplete, .. } = &mut interrupted {
        *incomplete = Some("native sweep stopped".into());
    }
    apply(&mut conn, &host, &interrupted, now(1.)).unwrap();
    drop(conn);
    let mut conn = crate::hub::open(&path).unwrap();
    publish(&conn, &[schedule()], now(300.)).unwrap();
    for (at, total) in [(301., 0), (602., 2)] {
        let retry = take(&mut conn, at);
        assert_eq!((retry.passed, retry.total), (1, 2));
        assert_eq!(retry.measured, Some(now(1.)));
        assert_eq!(retry.verified, None);
        let mut empty = report(&retry, 0);
        if let Request::Report {
            total: n,
            incomplete,
            ..
        } = &mut empty
        {
            *n = total;
            *incomplete = Some("native sweep stopped".into());
        }
        apply(&mut conn, &host, &empty, now(at + 1.)).unwrap();
    }
    let last = take(&mut conn, 903.);
    assert_eq!((last.passed, last.total), (1, 2));
    assert_eq!(last.measured, Some(now(1.)));
    assert_eq!(last.due, first.due);
    assert_eq!(last.verified, None);
    let mut wrong = report(&last, 2);
    if let Request::Report { target, .. } = &mut wrong {
        *target = Commit::new("bbbb").unwrap();
    }
    assert!(apply(&mut conn, &host, &wrong, now(904.)).is_err());
    assert!(apply(&mut conn, &host, &report(&first, 2), now(904.)).is_err());
    apply(&mut conn, &host, &report(&last, 2), now(905.)).unwrap();
    let next = take(&mut conn, 905. + 21600.);
    assert_eq!(next.verified, first.target);
    assert_eq!((next.passed, next.total, next.measured), (0, 0, None));
    drop(conn);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn an_older_dashboard_snapshot_and_a_rolled_back_policy_have_no_sweeps() {
    assert!(
        active(&Connection::open_in_memory().unwrap())
            .unwrap()
            .is_empty()
    );
    let (mut conn, host, _) = setup();
    let first = apply(&mut conn, &host, &claim("aaaa"), now(1.0))
        .unwrap()
        .job
        .unwrap();
    publish(&conn, &[], now(1.0)).unwrap();
    assert!(active(&conn).unwrap().is_empty());
    assert!(apply(&mut conn, &host, &report(&first, 2), now(1.0)).is_err());
    publish(&conn, &[schedule()], now(1.0)).unwrap();
    let retry = apply(&mut conn, &host, &claim("aaaa"), now(1.0))
        .unwrap()
        .job
        .unwrap();
    assert!(apply(&mut conn, &host, &report(&first, 2), now(2.0)).is_err());
    assert!(apply(&mut conn, &host, &report(&retry, 3), now(3.0)).is_err());
}

#[test]
fn a_missing_declaration_waits_for_the_next_master_and_never_certifies_the_old_one() {
    let (mut conn, host, _) = setup();
    let job = apply(&mut conn, &host, &claim("aaaa"), now(1.0))
        .unwrap()
        .job
        .unwrap();
    let mut pending = report(&job, 0);
    if let Request::Report {
        missing_manifest,
        total,
        incomplete,
        ..
    } = &mut pending
    {
        *missing_manifest = true;
        *total = 0;
        *incomplete = Some("this master does not include the family".into());
    }
    apply(&mut conn, &host, &pending, now(3.0)).unwrap();
    let next = apply(&mut conn, &host, &claim("bbbb"), now(303.0))
        .unwrap()
        .job
        .unwrap();
    assert_eq!(next.target.unwrap().as_str(), "bbbb");
    assert!(next.verified.is_none());
}

#[test]
fn an_interrupted_sweep_without_a_budget_runs_until_every_check_has_a_result() {
    let (mut conn, host, _) = setup();
    let daily = Schedule {
        hours: 24,
        ..schedule()
    };
    publish(&conn, &[daily], now(0.)).unwrap();
    let start = |conn: &mut Connection, master, seconds| {
        let reply = apply(conn, &host, &claim(master), now(seconds)).unwrap();
        assert!(reply.reserve);
        reply.job.unwrap()
    };
    let first = start(&mut conn, "aaaa", 21600.);
    let mut empty = report(&first, 0);
    if let Request::Report { total, .. } = &mut empty {
        *total = 0;
    }
    apply(&mut conn, &host, &empty, now(21601.)).unwrap();

    let partial = start(&mut conn, "bbbb", 21901.);
    assert_eq!(partial.target, first.target);
    apply(&mut conn, &host, &report(&partial, 1), now(21902.)).unwrap();
    let stopped = start(&mut conn, "bbbb", 22202.);
    assert_eq!(stopped.target, first.target);
    let mut interrupted = report(&stopped, 1);
    if let Request::Report {
        incomplete,
        stopped,
        finished,
        ..
    } = &mut interrupted
    {
        *incomplete = Some("stopped before the sweep finished".into());
        // An attempt that was stopped has not tried every check, whatever it says.
        (*stopped, *finished) = (true, true);
    }
    apply(&mut conn, &host, &interrupted, now(22203.)).unwrap();
    let retry = start(&mut conn, "bbbb", 22503.);
    assert_eq!(retry.target, first.target);
    apply(&mut conn, &host, &report(&retry, 2), now(22504.)).unwrap();
    let row = active(&conn).unwrap().pop().unwrap();
    assert_eq!(row.verified, retry.target);
    assert_eq!(row.due, now(86400.));
}

fn budgeted(minutes: f64) -> Schedule {
    Schedule {
        hours: 24,
        cpu_minutes: Some(minutes.try_into().unwrap()),
        ..schedule()
    }
}

/// `ran` checks passed of 1,000, ending at the check `cursor`, for `cpu_s` seconds.
fn partial(job: &Coverage, ran: u32, cursor: &str, cpu_s: u64) -> Request {
    let mut ended = report(job, ran);
    if let Request::Report {
        total,
        cursor: at,
        cpu_ms,
        ..
    } = &mut ended
    {
        *total = 1000;
        *at = Some(CheckName::new(cursor).unwrap());
        *cpu_ms = cpu_s * 1000;
    }
    ended
}

/// A matrix larger than its day's budget used to stay overdue until it had passed in full. Now
/// it stops for the day when the budget is spent and goes on from the same check.
#[test]
fn a_sweep_stops_when_its_budget_is_spent_and_carries_on_the_next_day() {
    let (mut conn, host, _) = setup();
    publish(&conn, &[budgeted(30.)], now(0.)).unwrap();
    let take = |conn: &mut Connection, master, at| {
        apply(conn, &host, &claim(master), now(at)).unwrap().job
    };
    let first = take(&mut conn, "aaaa", 0.).unwrap();
    assert_eq!(first.budget_left_s(), Some(1800.));
    apply(
        &mut conn,
        &host,
        &partial(&first, 300, "ios:c", 1200),
        now(1300.),
    )
    .unwrap();
    let second = take(&mut conn, "aaaa", 1700.).unwrap();
    assert_eq!(second.budget_left_s(), Some(600.));
    assert_eq!(second.cursor.as_ref().unwrap().as_str(), "ios:c");
    apply(
        &mut conn,
        &host,
        &partial(&second, 450, "ios:e", 700),
        now(2500.),
    )
    .unwrap();

    assert!(take(&mut conn, "bbbb", 86_399.).is_none());
    let next = take(&mut conn, "bbbb", 86_400.).unwrap();
    assert_eq!(next.target.as_ref().unwrap().as_str(), "bbbb");
    assert_eq!(next.cursor.as_ref().unwrap().as_str(), "ios:e");
    assert_eq!(next.budget_left_s(), Some(1800.));
    assert!(!next.silent(now(86_400. * 9.)));
}

/// On cygnus in December 2026 `client-corpus` spent 474 minutes of one day on builds and commands
/// that never gave a result.
#[test]
fn a_turn_without_a_result_is_charged_to_the_budget() {
    let (mut conn, host, _) = setup();
    publish(&conn, &[budgeted(30.)], now(0.)).unwrap();
    let job = apply(&mut conn, &host, &claim("aaaa"), now(0.)).unwrap();
    let mut nothing = report(&job.job.unwrap(), 0);
    if let Request::Report { incomplete, .. } = &mut nothing {
        *incomplete = Some("native sweep stopped".into());
    }
    apply(&mut conn, &host, &nothing, now(1800.)).unwrap();
    let row = active(&conn).unwrap().pop().unwrap();
    assert_eq!((row.due, row.fruitless), (now(86_400.), 1));
}

/// A failed check is a result. The sweep ends its day, the failure keeps its repair, and the next
/// run on another commit tries that check first and clears the repair once it passes.
#[test]
fn a_failure_ends_no_sweep_and_its_repair_clears_when_that_check_passes() {
    use ignite_core::tipround::native::Failure;
    let (mut conn, host, _) = setup();
    let first = apply(&mut conn, &host, &claim("aaaa"), now(0.))
        .unwrap()
        .job
        .unwrap();
    let broken = CheckName::new("ios:b").unwrap();
    let mut failure = report(&first, 1);
    if let Request::Report {
        failed, failures, ..
    } = &mut failure
    {
        *failed = Some(broken.clone());
        failures.push(Failure {
            key: serde_json::from_value(serde_json::json!({
                "check": "ios:b", "hash": "a".repeat(64),
            }))
            .unwrap(),
            output: "broken".into(),
        });
    }
    apply(&mut conn, &host, &failure, now(10.)).unwrap();
    let row = active(&conn).unwrap().pop().unwrap();
    assert!(row.failing() && row.due > now(10.));

    let again = apply(&mut conn, &host, &claim("aaaa"), now(21_610.))
        .unwrap()
        .job
        .unwrap();
    assert!(
        again.retry.is_empty(),
        "it can only fail again on this commit"
    );
    apply(&mut conn, &host, &report(&again, 2), now(21_620.)).unwrap();
    let next = apply(&mut conn, &host, &claim("bbbb"), now(43_220.))
        .unwrap()
        .job
        .unwrap();
    assert_eq!(next.retry, std::slice::from_ref(&broken));
    assert!(repairs(&conn).unwrap()[0].passed.is_none());
    let mut passed = report(&next, 1);
    if let Request::Report { cleared, .. } = &mut passed {
        cleared.push(broken);
    }
    apply(&mut conn, &host, &passed, now(43_230.)).unwrap();
    assert_eq!(repairs(&conn).unwrap()[0].passed, next.target);
}

/// A check that hangs every time has no verdict, and a sweep that has tried all of its checks
/// would only run it again.
#[test]
fn a_sweep_that_tried_every_check_is_done_for_the_day() {
    let (mut conn, host, _) = setup();
    let job = apply(&mut conn, &host, &claim("aaaa"), now(0.)).unwrap();
    let mut hung = report(&job.job.unwrap(), 1);
    if let Request::Report {
        incomplete,
        finished,
        ..
    } = &mut hung
    {
        *incomplete = Some("`ios:b` was killed: hung".into());
        *finished = true;
    }
    apply(&mut conn, &host, &hung, now(900.)).unwrap();
    let row = active(&conn).unwrap().pop().unwrap();
    assert_eq!(row.due, now(900. + 21_600.));
}

#[test]
fn a_paused_sweep_runs_again_once_its_ticket_is_gone() {
    let (mut conn, host, _) = setup();
    pause(&conn, "ios", Os::Macos, &"W1234".parse().unwrap()).unwrap();
    let job = |conn: &mut Connection, at| apply(conn, &host, &claim("aaaa"), now(at)).unwrap().job;
    assert!(job(&mut conn, 10.).is_none());
    resume(&conn, now(20.)).unwrap();
    assert!(job(&mut conn, 20.).is_some());
}

/// `client-corpus` stayed days overdue on cygnus in December 2026. Its 44 checks take several
/// turns, and each turn that ended after a check found a fault dropped the pin, so the next one
/// began again on a newer master. A fault is a verdict, and only an unanswered check is owed.
#[test]
fn an_exploration_fault_keeps_the_pin_and_counts_as_a_verdict() {
    let (mut conn, host, _) = setup();
    let first = apply(&mut conn, &host, &claim("aaaa"), now(1.))
        .unwrap()
        .job
        .unwrap();
    let mut turn_over = report(&first, 0);
    if let Request::Report {
        found,
        incomplete,
        stopped,
        ..
    } = &mut turn_over
    {
        *found = 1;
        *incomplete = Some("native sweep stopped".into());
        *stopped = true;
    }
    apply(&mut conn, &host, &turn_over, now(2.)).unwrap();
    let row = active(&conn).unwrap().pop().unwrap();
    assert!(row.verified.is_none() && !row.stalled && !row.failing());

    let second = apply(&mut conn, &host, &claim("bbbb"), now(400.))
        .unwrap()
        .job
        .unwrap();
    assert_eq!(second.target, first.target);
    assert_eq!((second.passed, second.found), (0, 1));
    let with_found = |passed, count| {
        let mut done = report(&second, passed);
        if let Request::Report { found, .. } = &mut done {
            *found = count;
        }
        done
    };
    // More verdicts than checks is no inventory.
    assert!(apply(&mut conn, &host, &with_found(2, 1), now(401.)).is_err());
    apply(&mut conn, &host, &with_found(1, 1), now(401.)).unwrap();
    let row = active(&conn).unwrap().pop().unwrap();
    assert_eq!(row.verified, first.target);
    assert!(row.failure.is_none() && row.due > now(401.));
    assert!(repairs(&conn).unwrap().is_empty());
}

#[test]
fn a_late_daily_sweep_skips_missed_intervals_and_keeps_its_boundary() {
    let (mut conn, host, _) = setup();
    let daily = Schedule {
        hours: 24,
        ..schedule()
    };
    let start = now(123.456);
    publish(&conn, &[daily], start).unwrap();
    let day = 86_400.;
    let take = |conn: &mut Connection, at| apply(conn, &host, &claim("aaaa"), at).unwrap().job;
    let first = take(&mut conn, start).unwrap();
    let late = start.plus_seconds(2. * day + 600.);
    apply(&mut conn, &host, &report(&first, 2), late).unwrap();
    let next = start.plus_seconds(3. * day);
    assert!(take(&mut conn, next.plus_seconds(-0.001)).is_none());
    let second = take(&mut conn, next).unwrap();
    assert_eq!(second.due, next);
    // A pass exactly on a later boundary covers that interval too.
    let boundary = next.plus_seconds(day);
    apply(&mut conn, &host, &report(&second, 2), boundary).unwrap();
    assert!(take(&mut conn, boundary).is_none());
    assert_eq!(active(&conn).unwrap()[0].due, boundary.plus_seconds(day));
}

#[test]
fn nightly_cloud_work_is_separate_from_local_attempts_and_requires_the_live_pin() {
    let (mut conn, host, _) = setup();
    let mut nightly = schedule();
    nightly.cloud = true;
    nightly.hours = 24;
    publish(&conn, &[nightly], now(0.0)).unwrap();
    assert!(
        apply(&mut conn, &host, &claim("aaaa"), now(1.0))
            .unwrap()
            .job
            .is_none()
    );
    let target = Commit::new("bbbb").unwrap();
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    let expires = now(NIGHT_S);
    let leased = claim_cloud(&tx, "ios", &target, expires, now(1.0))
        .unwrap()
        .unwrap();
    assert_eq!(leased.target.as_ref(), Some(&target));
    assert!(
        claim_cloud(&tx, "ios", &target, expires, now(2.0))
            .unwrap()
            .is_none()
    );
    let advanced = Commit::new("cccc").unwrap();
    assert!(
        claim_cloud(&tx, "ios", &advanced, expires, now(7201.0))
            .unwrap()
            .is_none()
    );
    tx.commit().unwrap();
    let result = report(&leased, 2);
    assert!(apply(&mut conn, &host, &result, now(7202.0)).is_err());
    report_cloud(&conn, &result, now(7202.0)).unwrap();
    assert!(report_cloud(&conn, &result, now(7203.0)).is_err());
    let mut row = active(&conn).unwrap().pop().unwrap();
    assert_eq!(row.verified, Some(target));
    assert_eq!(row.due, now(86_400.));
    assert!(
        claim_cloud(&conn, "ios", &advanced, expires, now(7204.))
            .unwrap()
            .is_none()
    );

    // Simulate the deadline a previous hub stored after this pass.
    row.due = now(86_400. + 7202.);
    row.next_try = row.due;
    save(&conn, &row).unwrap();
    let next = now(86_400.);
    let job = claim_cloud(&conn, "ios", &advanced, next.plus_seconds(NIGHT_S), next)
        .unwrap()
        .unwrap();
    assert_eq!(job.target, Some(advanced));
    assert_eq!(job.due, next);
}

#[test]
fn new_daily_sweeps_spread_over_the_day_and_a_reserved_one_claims_the_reserve_when_due() {
    let (mut conn, host, _) = setup();
    let daily = |family: &str, reserved, host: &str| Schedule {
        family: family.into(),
        hours: 24,
        reserved,
        host: Some(host.into()),
        ..schedule()
    };
    let schedules = [
        schedule(),
        daily("a", true, "primary"),
        daily("b", false, "primary"),
        daily("c", true, "primary"),
        daily("d", true, "other"),
    ];
    let start = now(100.0);
    publish(&conn, &schedules, start).unwrap();
    let due = |conn: &Connection, family: &str| {
        let row = active(conn)
            .unwrap()
            .into_iter()
            .find(|r| r.schedule.family == family)
            .unwrap();
        (row.due, row.next_try)
    };
    // The six-hour sweep was published earlier and keeps its deadline.
    assert_eq!(due(&conn, "ios").0, now(0.0));
    for (family, hours) in [("a", 0.0), ("b", 8.0), ("c", 16.0), ("d", 0.0)] {
        let at = start.plus_seconds(hours * 3600.0);
        assert_eq!(due(&conn, family), (at, at), "{family}");
    }
    // Another publication with one more sweep moves none of the others.
    let mut more = schedules.to_vec();
    more.push(daily("e", false, "primary"));
    publish(&conn, &more, now(200.0)).unwrap();
    assert_eq!(due(&conn, "c").0, start.plus_seconds(16.0 * 3600.0));
    assert_eq!(due(&conn, "e").0, now(200.0));

    // Before it is due the reserved sweep is not offered; once due it takes the reserve
    // at once, while an ordinary daily sweep waits six hours overdue for it.
    let rows = active(&conn).unwrap();
    let row = |family: &str| rows.iter().find(|r| r.schedule.family == family).unwrap();
    let c_due = row("c").due;
    assert!(!row("c").reserve(c_due.plus_seconds(-1.0)));
    assert!(row("c").reserve(c_due));
    assert!(!row("b").reserve(row("b").due.plus_seconds(3600.0)));
    let ios = apply(&mut conn, &host, &claim("aaaa"), start).unwrap();
    assert_eq!(ios.job.unwrap().schedule.family, "ios");
    assert!(!ios.reserve);
    let a = apply(&mut conn, &host, &claim("aaaa"), start).unwrap();
    assert_eq!(a.job.unwrap().schedule.family, "a");
    assert!(a.reserve);
}
