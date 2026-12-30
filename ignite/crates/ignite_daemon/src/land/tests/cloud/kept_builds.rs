//! What a pass of a cloud landing leaves for the next one to compile. Cargo compiles a crate again
//! when a file of it has a newer modification time, so these tests read the time of a library that
//! landed after the change's base at each run of the checks.

use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use ignite_core::config::LandMode;
use ignite_core::protocol::client::Exit;

use super::super::watch::in_activity;
use super::Container;
use crate::steps;
use crate::trees::tests::Fixture;

/// Each time the library had, one per run of the checks.
type Times = Arc<Mutex<Vec<SystemTime>>>;

/// A ticket that edits `a.txt`, with a library landed since its base that its check reads too.
fn container() -> (Container, ignite_core::ids::Commit) {
    let mut container = Container::new(
        Fixture::checkout_only(1),
        vec![("unit:a", vec!["a.txt", "lib.txt", "b.txt"])],
    );
    container.ctx.config.land.mode = LandMode::Verdict;
    container.ctx.config.land.recheck_builds = true;
    container.gate.builds.lock().unwrap().push("unit");
    let path = container.lease.path.clone();
    let head = Fixture::edit(&path, &[("a.txt", "mine\n")], "the ticket's edit");
    container
        .f
        .land_other(&[("lib.txt", "landed since the base\n")], "a library");
    (container, head)
}

/// Runs `during` with the number of each run of the checks, from 1, and notes the library's time.
fn at_each_run(container: &Container, during: impl Fn(usize) + Send + 'static) -> Times {
    let times = Times::default();
    let (slot, path) = (times.clone(), container.lease.path.join("lib.txt"));
    container.gate.during_recheck(move || {
        let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
        let n = {
            let mut times = slot.lock().unwrap();
            times.push(modified);
            times.len()
        };
        during(n);
    });
    times
}

/// Lands an edit of `path` while the lease of `main` is free.
fn other_lands(container: &Container) -> impl Fn(&'static str, &'static str) + Send + 'static {
    let (hub, land_other) = (container.hub.clone(), container.f.push_other_hook());
    move |path, text| {
        hub.other_takes("main", || land_other(&[(path, text)], "another landing"));
    }
}

/// The turn's limit stops the second pass in its build. The third pass continues that build,
/// because nothing wrote the library again between them.
#[test]
fn a_pass_after_a_turn_that_was_cut_off_continues_its_build() {
    let (container, head) = container();
    let (lands, passes) = (other_lands(&container), container.landing.pause.clone());
    let times = at_each_run(&container, move |n| {
        if n == 1 {
            lands("b.txt", "one\n");
            passes(200.0);
        } else if n == 2 {
            passes(4.0 * 60.0);
            let activity = steps::current().expect("the landing's activity");
            assert!(activity.wait_stop_requested(Duration::from_secs(120)));
        }
    });

    let (_, reply) = in_activity(|| container.land());

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let cut_off = "turn ended after 4 minutes";
    assert!(reply.text.contains(cut_off), "{}", reply.text);
    let times = times.lock().unwrap().clone();
    assert_eq!(times.len(), 3, "{}", reply.text);
    assert_eq!(times[0], times[1], "the turn wrote the library again");
    assert_eq!(times[1], times[2], "the pass after it wrote it again");
    container.assert_back_on_branch(&head);
}

/// The check fails on the replay and on `main`, and a repair lands meanwhile, so the pass is lost.
/// The run on `main` and the next pass each compile only what differs between their commits.
#[test]
fn a_failure_compared_with_staging_keeps_the_build_for_the_run_there_and_the_next_pass() {
    let (container, head) = container();
    let broken = ("unit:a", "b.txt", "broken\n");
    container.gate.broken_by.lock().unwrap().push(broken);
    container.f.land_other_hook()(&[("b.txt", "broken\n")], "break b");
    let lands = other_lands(&container);
    let times = at_each_run(&container, move |n| {
        if n == 2 {
            lands("b.txt", "repaired\n");
        }
    });

    let reply = container.land();

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    // The next pass runs the check at the new tip first, and then on its replay.
    let times = times.lock().unwrap().clone();
    assert_eq!(times.len(), 4, "{}", reply.text);
    let wrote = "a run wrote the library again";
    assert!(
        times.iter().all(|time| *time == times[0]),
        "{wrote}: {times:?}"
    );
    container.assert_back_on_branch(&head);
}

/// A landing that changes the library between two passes gives it a new time, so it is compiled
/// from the new text and not taken from the build that the landing kept.
#[test]
fn a_pass_builds_a_library_that_a_landing_changed_after_a_cut_off_turn() {
    let (container, head) = container();
    let lib = container.lease.path.join("lib.txt");
    let (lands, passes) = (other_lands(&container), container.landing.pause.clone());
    let texts = Arc::new(Mutex::new(Vec::new()));
    let slot = texts.clone();
    // The lease is the landing's own during its turn, so the library changes after it.
    let times = at_each_run(&container, move |n| {
        slot.lock()
            .unwrap()
            .push(std::fs::read_to_string(&lib).unwrap());
        if n == 1 {
            lands("b.txt", "one\n");
            passes(200.0);
        } else if n == 2 {
            passes(4.0 * 60.0);
            let activity = steps::current().expect("the landing's activity");
            assert!(activity.wait_stop_requested(Duration::from_secs(120)));
        } else if n == 3 {
            lands("lib.txt", "changed\n");
        }
    });

    let (_, reply) = in_activity(|| container.land());

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let times = times.lock().unwrap().clone();
    assert_eq!(times.len(), 4, "{}", reply.text);
    assert_eq!(times[1], times[2]);
    assert_ne!(times[2], times[3], "the last pass kept the older library");
    assert_eq!(texts.lock().unwrap()[3], "changed\n");
    container.assert_back_on_branch(&head);
}
