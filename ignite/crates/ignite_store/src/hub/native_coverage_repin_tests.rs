//! An interrupted host sweep moves to the current `master` once it has held its pin for a whole
//! schedule interval, so a change to the family's listing reaches it (see `stale_pin`).

use super::tests::{claim, now, report, setup};
use super::*;

fn interrupt(job: &Coverage) -> Request {
    let mut stopped = report(job, 1);
    if let Request::Report { incomplete, .. } = &mut stopped {
        *incomplete = Some("native sweep stopped".into());
    }
    stopped
}

#[test]
fn an_interrupted_sweep_moves_to_master_after_one_schedule_interval() {
    let (mut conn, host, _) = setup();
    let hours = 6. * 3600.;
    let first = apply(&mut conn, &host, &claim("aaaa"), now(0.)).unwrap().job.unwrap();
    apply(&mut conn, &host, &interrupt(&first), now(60.)).unwrap();

    // Inside the interval the sweep resumes on its pin and keeps its count.
    let resumed = apply(&mut conn, &host, &claim("bbbb"), now(hours - 1.)).unwrap().job.unwrap();
    assert_eq!(resumed.target.as_ref().unwrap().as_str(), "aaaa");
    assert_eq!((resumed.started, resumed.passed), (Some(now(0.)), 1));
    apply(&mut conn, &host, &interrupt(&resumed), now(hours)).unwrap();

    // Past it, the claim pins the current master and starts a new count.
    let moved = apply(&mut conn, &host, &claim("bbbb"), now(hours + 400.)).unwrap().job.unwrap();
    assert_eq!(moved.target.as_ref().unwrap().as_str(), "bbbb");
    assert_eq!((moved.started, moved.passed, moved.total), (Some(now(hours + 400.)), 0, 0));
    assert_eq!(moved.due, first.due);
    assert!(apply(&mut conn, &host, &report(&resumed, 2), now(hours + 500.)).is_err());
    apply(&mut conn, &host, &report(&moved, 2), now(hours + 600.)).unwrap();
    let row = active(&conn).unwrap().remove(0);
    assert_eq!(row.verified.unwrap().as_str(), "bbbb");
}

#[test]
fn a_pin_that_is_still_master_is_kept_however_old() {
    let (mut conn, host, _) = setup();
    let first = apply(&mut conn, &host, &claim("aaaa"), now(0.)).unwrap().job.unwrap();
    apply(&mut conn, &host, &interrupt(&first), now(60.)).unwrap();
    let later = apply(&mut conn, &host, &claim("aaaa"), now(86_400.)).unwrap().job.unwrap();
    assert_eq!((later.started, later.passed), (Some(now(0.)), 1));
}
