//! A landing on the exact tip whose failing check fails on `staging` too, while `staging` moves
//! during the comparison: the gate goes on without the check, and the next pass runs only it.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::BaselineResolution;

use super::World;
use super::races::{CORE, IGNITE_B, cloud_ignite_change_with, comments, judged};

/// The input of the failing check that other landings edit.
const THEIRS: &str = "engine/e.rs";
/// What [`THEIRS`] holds after each landing of another machine. `fs:all` fails with each one.
const BROKEN: [&str; 6] = ["bad 0", "bad 1", "bad 2", "bad 3", "bad 4", "bad 5"];

/// A cloud landing of an Ignite change. `fs:all`, of a family that the exact tip is not for,
/// fails on `staging`. Another machine lands an edit of its input during each of the first
/// `moves` runs of checks outside the gate, each taking `seconds`. The check goes on failing
/// for the first `broken` texts of the file, and passes after that.
fn moving(moves: usize, broken: usize, seconds: f64) -> Arc<World> {
    let world = cloud_ignite_change_with(vec![
        ("rel:smoke", vec![CORE, IGNITE_B]),
        ("fs:all", vec![CORE, THEIRS]),
        ("fs:rest", vec![CORE]),
    ]);
    let texts = BROKEN.map(|text| ("fs:all", THEIRS, text));
    world.gate.broken_by.lock().unwrap().extend(texts);
    world.git.land_other(&[(THEIRS, BROKEN[0])]);
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let runs = AtomicUsize::new(0);
    world.gate.during_recheck(move || {
        let n = runs.fetch_add(1, Ordering::SeqCst) + 1;
        if n <= moves {
            let fixed = format!("fixed {n}");
            let text = if n < broken { BROKEN[n] } else { &fixed };
            // A turn holds the lease, which keeps the other machine from landing.
            if hub.other_takes("staging", || git.land_other(&[(THEIRS, text)])) {
                clock.advance(seconds);
            }
        }
    });
    world
}

/// The names of the checks that each run outside the gate ran.
fn runs(world: &World) -> Vec<Vec<String>> {
    let runs = world.gate.checks_runs.lock().unwrap();
    runs.iter().map(|(_, checks)| checks.clone()).collect()
}

/// One landing lost two passes in a row this way, 82 minutes, and then began its gate again.
#[test]
fn a_failure_that_staging_has_too_costs_no_second_gate_when_staging_moves() {
    let world = moving(1, BROKEN.len(), 300.0);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    // The gate, and the same gate without the check. The second pass judged no family.
    assert_eq!(judged(&world).len(), 2, "{:?}", judged(&world));
    let passes = world.gate.passes.lock().unwrap().clone();
    assert_eq!(passes[0], ["rel:smoke", "fs:all", "fs:rest"]);
    assert!(passes[1].is_empty(), "{passes:?}");
    // The second pass ran the check alone, on the tip it landed on, and filed it there.
    assert_eq!(runs(&world), [["fs:all"], ["fs:all"]]);
    let regressions = world.hub.hub.regressions();
    assert_eq!(regressions.len(), 1, "{regressions:?}");
    let onto = world.git.parent_of(&world.git.tip_now()).unwrap();
    assert_eq!(regressions[0].first_bad, onto);
    assert!(reply.text.contains("fs:all (tk.1)"), "{}", reply.text);
    let posted = comments(&world);
    assert_eq!(posted.len(), 1, "{posted:?}");
    assert!(
        posted[0].contains("staging advanced during the baseline check of fs:all"),
        "{posted:?}"
    );
}

#[test]
fn every_pass_that_staging_moves_in_again_runs_only_the_check() {
    let world = moving(4, BROKEN.len(), 300.0);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 5 ("), "{}", reply.text);
    assert_eq!(judged(&world).len(), 2, "{:?}", judged(&world));
    assert_eq!(runs(&world).len(), 5);
    assert_eq!(world.hub.hub.regressions().len(), 1);
    assert_eq!(world.git.pushes().len(), 1);
    // Each run took longer than a turn may last, so none held the lease.
    assert_eq!(world.hub.turns_taken(), 0);
}

/// `staging` moves in every run that does not hold the lease, but a run is short enough for a
/// turn, in which the failure is filed.
#[test]
fn a_short_check_is_filed_in_the_landings_turn() {
    let world = moving(BROKEN.len() - 1, BROKEN.len(), 60.0);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 1);
    assert_eq!(world.hub.holder("staging"), None);
    assert_eq!(judged(&world).len(), 2, "{:?}", judged(&world));
    assert_eq!(world.hub.hub.regressions().len(), 1);
}

/// A commit on `staging` fixes the check, and it passes with the change as well.
#[test]
fn a_check_that_staging_fixed_runs_with_the_change_before_it_lands() {
    let world = moving(1, 1, 300.0);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    // On the old tip, on the new one, and with the change.
    assert_eq!(runs(&world), [["fs:all"], ["fs:all"], ["fs:all"]]);
    assert_eq!(judged(&world).len(), 2, "{:?}", judged(&world));
    assert!(world.hub.hub.regressions().is_empty());
    assert!(!reply.text.contains("known-failing"), "{}", reply.text);
    assert_eq!(world.git.pushes().len(), 1);
}

/// The change breaks the check as well, which shows once a commit on `staging` fixes it there.
#[test]
fn a_change_that_breaks_the_check_too_is_refused_once_staging_fixed_it() {
    for broken in 1..4 {
        let world = moving(broken, broken, 300.0);
        let own = ("fs:all", CORE, "mine");
        world.gate.broken_by.lock().unwrap().push(own);

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::CheckFailed, "{broken}: {}", reply.text);
        assert!(
            reply.text.contains("fs:all passes at"),
            "{broken}: {}",
            reply.text
        );
        assert!(world.git.pushes().is_empty());
        assert!(world.hub.hub.regressions().is_empty());
    }
}

/// Two checks fail with the change. One fails on `staging` too, which moves meanwhile, and the
/// other passes there, so the landing is refused in the pass that found it.
#[test]
fn a_check_that_passes_on_staging_refuses_the_landing_although_staging_moved() {
    let world = moving(1, BROKEN.len(), 300.0);
    let own = ("rel:smoke", CORE, "mine");
    world.gate.broken_by.lock().unwrap().push(own);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(reply.text.contains("rel:smoke passes at"), "{}", reply.text);
    assert_eq!(judged(&world).len(), 1);
    assert!(world.git.pushes().is_empty());
}

/// Only the fleet can confirm a failure that a cloud container saw. The landing asks it before
/// the second pass, whose own question it answers with the repair's ticket.
#[test]
fn a_cloud_landing_asks_the_fleet_as_soon_as_staging_has_moved() {
    let world = moving(1, BROKEN.len(), 300.0);
    let request = BaselineResolution::Verification {
        ticket: "Tverify".parse().unwrap(),
    };
    let repair = BaselineResolution::Repair {
        ticket: "Trepair".parse().unwrap(),
    };
    *world.hub.cloud_baselines.lock().unwrap() = Some([request, repair].into());
    world.hub.verifies_superseded.store(true, Ordering::SeqCst);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("fs:all (Trepair)"), "{}", reply.text);
    let reports = world.hub.baseline_reports.lock().unwrap();
    let asked: Vec<bool> = reports.iter().map(|report| report.superseded).collect();
    assert_eq!(asked, [true, false]);
    assert_eq!(judged(&world).len(), 2, "{:?}", judged(&world));
}

/// The fleet passes the check on `staging`, so only the fleet can judge the change.
#[test]
fn a_failure_of_the_container_alone_is_sent_to_the_fleet() {
    let world = moving(1, BROKEN.len(), 300.0);
    // The first question is answered at the tip that the second pass is on.
    *world.hub.cloud_baselines.lock().unwrap() = Some([BaselineResolution::Passed].into());

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(
        reply.text.contains("in this container too")
            && reply.text.contains("ignite release --needs fleet"),
        "{}",
        reply.text
    );
    assert!(world.git.pushes().is_empty());
}
