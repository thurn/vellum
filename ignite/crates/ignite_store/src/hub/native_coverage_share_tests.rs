//! A host sweep that needs a new pin shares the commit of the host's newest pin set within two
//! hours, so the host's sweeps take turns in one landing tree without rebuilding their products
//! for a different commit each turn. A sweep whose last attempt failed, or whose pin went
//! stale, still pins `master` (see `shared_pin`).

use super::tests::{claim, now, report, schedule, setup};
use super::*;
use ignite_core::ids::CheckName;

/// Publishes the `ios` sweep and a second sweep, `android`, on the same host, both due now.
fn two_sweeps(conn: &Connection) {
    let other = Schedule {
        family: "android".into(),
        ..schedule()
    };
    publish(conn, &[schedule(), other], now(0.)).unwrap();
}

fn take(conn: &mut Connection, host: &MachineId, master: &str, seconds: f64) -> Coverage {
    apply(conn, host, &claim(master), now(seconds))
        .unwrap()
        .job
        .unwrap()
}

fn pin(job: &Coverage) -> &str {
    job.target.as_ref().unwrap().as_str()
}

#[test]
fn a_new_pin_shares_the_hosts_recent_pin_and_moves_to_master_after_two_hours() {
    let (mut conn, host, _) = setup();
    two_sweeps(&conn);
    let first = take(&mut conn, &host, "aaaa", 0.);
    assert_eq!(pin(&first), "aaaa");
    // Within two hours of that pin, the other sweep takes the same commit, not master.
    let second = take(&mut conn, &host, "bbbb", 60.);
    assert_ne!(second.schedule, first.schedule);
    assert_eq!(pin(&second), "aaaa");
    apply(&mut conn, &host, &report(&first, 2), now(120.)).unwrap();
    apply(&mut conn, &host, &report(&second, 2), now(180.)).unwrap();

    // Both passed and are due again six hours later. The newest pin is then hours old, and
    // it is the commit each of them verified, so the next claim pins master.
    let later = take(&mut conn, &host, "cccc", 6. * 3600. + 200.);
    assert_eq!(pin(&later), "cccc");
    let other = take(&mut conn, &host, "dddd", 6. * 3600. + 260.);
    assert_eq!(pin(&other), "cccc");
}

#[test]
fn a_sweep_whose_attempt_failed_pins_master_rather_than_the_shared_pin() {
    let (mut conn, host, _) = setup();
    two_sweeps(&conn);
    let first = take(&mut conn, &host, "aaaa", 0.);
    let mut failure = report(&first, 1);
    if let Request::Report { failed, .. } = &mut failure {
        let family = &first.schedule.family;
        *failed = Some(CheckName::new(format!("{family}:b")).unwrap());
    }
    apply(&mut conn, &host, &failure, now(10.)).unwrap();
    // The failure released the first pin, so the other sweep pins master.
    let second = take(&mut conn, &host, "bbbb", 60.);
    assert_eq!(pin(&second), "bbbb");

    // The failed sweep's retry is due after its wait. A repair needs the newest commit, so it
    // pins master although the other sweep's pin is recent.
    let retry = take(&mut conn, &host, "cccc", 3600.);
    assert_eq!(retry.schedule, first.schedule);
    assert!(retry.failure.is_some());
    assert_eq!(pin(&retry), "cccc");
}
