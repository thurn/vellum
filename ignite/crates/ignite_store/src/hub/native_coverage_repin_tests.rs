//! An interrupted host sweep moves to the current `master` when its latest attempt made no
//! progress, when the family's CPU share changed since it was pinned, when it is a day overdue and
//! a whole turn of the longest kind passed nothing new, or once it has held its pin
//! for a whole schedule interval and at least a day, so a change to the family's listing reaches
//! it (see `stale_pin`).

use super::tests::{claim, now, report, schedule, setup};
use super::*;

fn interrupt(job: &Coverage) -> Request {
    interrupt_at(job, 1)
}

fn interrupt_at(job: &Coverage, passed: u32) -> Request {
    let mut stopped = report(job, passed);
    if let Request::Report { incomplete, .. } = &mut stopped {
        *incomplete = Some("native sweep stopped".into());
    }
    stopped
}

#[test]
fn an_interrupted_sweep_moves_to_master_after_a_day() {
    let (mut conn, host, _) = setup();
    // The schedule's interval is six hours, so the day is the longer bound.
    let hours = 24. * 3600.;
    let first = apply(&mut conn, &host, &claim("aaaa"), now(0.))
        .unwrap()
        .job
        .unwrap();
    apply(&mut conn, &host, &interrupt(&first), now(60.)).unwrap();

    // Within the day the sweep resumes on its pin and keeps its count.
    let resumed = apply(&mut conn, &host, &claim("bbbb"), now(hours - 1.))
        .unwrap()
        .job
        .unwrap();
    assert_eq!(resumed.target.as_ref().unwrap().as_str(), "aaaa");
    assert_eq!((resumed.started, resumed.passed), (Some(now(0.)), 1));
    apply(&mut conn, &host, &interrupt(&resumed), now(hours)).unwrap();

    // After it, the claim pins the current master and starts a new count.
    let moved = apply(&mut conn, &host, &claim("bbbb"), now(hours + 400.))
        .unwrap()
        .job
        .unwrap();
    assert_eq!(moved.target.as_ref().unwrap().as_str(), "bbbb");
    assert_eq!(
        (moved.started, moved.passed, moved.total),
        (Some(now(hours + 400.)), 0, 0)
    );
    assert_eq!(moved.due, first.due);
    assert!(apply(&mut conn, &host, &report(&resumed, 2), now(hours + 500.)).is_err());
    apply(&mut conn, &host, &report(&moved, 2), now(hours + 600.)).unwrap();
    let row = active(&conn).unwrap().remove(0);
    assert_eq!(row.verified.unwrap().as_str(), "bbbb");
}

#[test]
fn a_pin_that_is_still_master_is_kept_however_old() {
    let (mut conn, host, _) = setup();
    let first = apply(&mut conn, &host, &claim("aaaa"), now(0.))
        .unwrap()
        .job
        .unwrap();
    apply(&mut conn, &host, &interrupt(&first), now(60.)).unwrap();
    let later = apply(&mut conn, &host, &claim("aaaa"), now(3. * 86_400.))
        .unwrap()
        .job
        .unwrap();
    assert_eq!((later.started, later.passed), (Some(now(0.)), 1));
}

#[test]
fn a_sweep_whose_attempt_made_no_progress_moves_to_master() {
    let (mut conn, host, _) = setup();
    let first = apply(&mut conn, &host, &claim("aaaa"), now(0.))
        .unwrap()
        .job
        .unwrap();
    // Killed as hung before any check passed: no verdict and no more passed checks.
    apply(&mut conn, &host, &interrupt_at(&first, 0), now(900.)).unwrap();
    let moved = apply(&mut conn, &host, &claim("bbbb"), now(1_300.))
        .unwrap()
        .job
        .unwrap();
    assert_eq!(moved.target.as_ref().unwrap().as_str(), "bbbb");
    assert_eq!(moved.started, Some(now(1_300.)));
}

/// On jarvis in December 2026, `client-interface-frame-limits` was killed at its 900-second
/// hang limit and offered again five minutes later, all day. Stuck attempts in a row now wait
/// twice as long each time, up to four hours, and an attempt that progresses resets the wait.
#[test]
fn stuck_attempts_in_a_row_back_off_until_one_progresses() {
    let (mut conn, host, _) = setup();
    let mut at = 0.;
    let mut waits = Vec::new();
    for master in [
        "aaaa", "bbbb", "cccc", "dddd", "eeee", "ffff", "abab", "acac",
    ] {
        let job = apply(&mut conn, &host, &claim(master), now(at))
            .unwrap()
            .job
            .unwrap();
        assert_eq!(job.target.as_ref().unwrap().as_str(), master);
        at += 900.;
        apply(&mut conn, &host, &interrupt_at(&job, 0), now(at)).unwrap();
        let row = active(&conn).unwrap().remove(0);
        waits.push(row.next_try.seconds_since(now(at)));
        // Not offered before its wait is over.
        assert!(
            apply(
                &mut conn,
                &host,
                &claim(master),
                now(at + waits.last().unwrap() - 1.)
            )
            .unwrap()
            .job
            .is_none()
        );
        at += waits.last().unwrap();
    }
    assert_eq!(
        waits,
        [300., 600., 1_200., 2_400., 4_800., 9_600., 14_400., 14_400.]
    );

    // An attempt that passes a check is progress: the next unfinished attempt waits five
    // minutes again.
    let job = apply(&mut conn, &host, &claim("adad"), now(at))
        .unwrap()
        .job
        .unwrap();
    apply(&mut conn, &host, &interrupt_at(&job, 1), now(at + 60.)).unwrap();
    let row = active(&conn).unwrap().remove(0);
    assert_eq!(row.stuck_streak, 0);
    assert_eq!(row.next_try, now(at + 360.));
}

#[test]
fn a_sweep_that_found_no_tree_or_ended_its_turn_keeps_its_pin() {
    let (mut conn, host, _) = setup();
    let first = apply(&mut conn, &host, &claim("aaaa"), now(0.))
        .unwrap()
        .job
        .unwrap();
    let mut no_tree = report(&first, 0);
    if let Request::Report { total, .. } = &mut no_tree {
        *total = 0;
    }
    apply(&mut conn, &host, &no_tree, now(60.)).unwrap();
    let retry = apply(&mut conn, &host, &claim("bbbb"), now(400.))
        .unwrap()
        .job
        .unwrap();
    assert_eq!(retry.target.as_ref().unwrap().as_str(), "aaaa");
    let mut turn_over = interrupt_at(&retry, 0);
    if let Request::Report { stopped, .. } = &mut turn_over {
        *stopped = true;
    }
    apply(&mut conn, &host, &turn_over, now(500.)).unwrap();
    let resumed = apply(&mut conn, &host, &claim("bbbb"), now(900.))
        .unwrap()
        .job
        .unwrap();
    assert_eq!(resumed.target.as_ref().unwrap().as_str(), "aaaa");
}

#[test]
fn a_changed_cpu_share_moves_a_progressing_sweep_to_master() {
    let (mut conn, host, _) = setup();
    let first = apply(&mut conn, &host, &claim("aaaa"), now(0.))
        .unwrap()
        .job
        .unwrap();
    apply(&mut conn, &host, &interrupt(&first), now(60.)).unwrap();
    // Master declares the family with a smaller share, such as a listing cut to a daily slice.
    let cut = Schedule {
        cpu_minutes: Some(160.0.try_into().unwrap()),
        ..schedule()
    };
    publish(&conn, std::slice::from_ref(&cut), now(100.)).unwrap();
    let moved = apply(&mut conn, &host, &claim("bbbb"), now(400.))
        .unwrap()
        .job
        .unwrap();
    assert_eq!(moved.target.as_ref().unwrap().as_str(), "bbbb");
    assert_eq!(moved.pinned_share, cut.cpu_minutes);
    assert_eq!(moved.due, first.due);

    // On the new pin, the same share keeps the pin while the sweep progresses.
    apply(&mut conn, &host, &interrupt(&moved), now(500.)).unwrap();
    let resumed = apply(&mut conn, &host, &claim("cccc"), now(900.))
        .unwrap()
        .job
        .unwrap();
    assert_eq!(resumed.target.as_ref().unwrap().as_str(), "bbbb");
}

/// On cygnus in December 2026 a day-overdue `client-windows-test` sweep kept a pin that lacked a
/// test fix master already had, although its 90-minute turns ran out with nothing new passed.
#[test]
fn an_overdue_sweep_that_wasted_its_longest_turn_moves_to_master() {
    use ignite_core::tipround::native::{REPAIR_AFTER_S, STALLED_TURN_S};
    let pin_after = |start: f64, length: f64, passed: u32| {
        let (mut conn, host, _) = setup();
        let first = apply(&mut conn, &host, &claim("aaaa"), now(start))
            .unwrap()
            .job
            .unwrap();
        let mut turn_over = interrupt_at(&first, passed);
        if let Request::Report { stopped, .. } = &mut turn_over {
            *stopped = true;
        }
        let end = start + length;
        apply(&mut conn, &host, &turn_over, now(end)).unwrap();
        let next = apply(&mut conn, &host, &claim("bbbb"), now(end + 400.))
            .unwrap()
            .job
            .unwrap();
        next.target.unwrap().as_str().to_owned()
    };
    // The pin is under two hours old in every case, so its age alone never moves it.
    let late = REPAIR_AFTER_S - 600.;
    assert_eq!(pin_after(late, STALLED_TURN_S, 0), "bbbb");
    // The turn passed a check, was cut short, or belongs to a sweep less than a day late.
    assert_eq!(pin_after(late, STALLED_TURN_S, 1), "aaaa");
    assert_eq!(pin_after(late, 900., 0), "aaaa");
    assert_eq!(pin_after(0., STALLED_TURN_S, 0), "aaaa");
}
