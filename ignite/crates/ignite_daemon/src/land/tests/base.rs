//! A gate that fails on a check which already fails at the tip the landing was rebased onto:
//! the landing compares the check there, from the cache or by running it, and lands with the
//! check known to fail only when it fails there too.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use ignite_core::capacity::Floor;
use ignite_core::config::LandMode;
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::tickets::{BatchRequest, Operation};
use ignite_core::protocol::{Class, Outcome};
use ignite_core::traits::{Clock, Error, Hub};

use super::fakes::{key, store};
use super::{World, world_with_checks};
use crate::handles::Waited;
use crate::land::attribution::{self, AttributionVerb};
use crate::sched::{GrantRequest, Limits, Scheduler};
use crate::server::{Registry, Server};
use crate::steps::{self, Steps};

/// A world whose `unit:both` reads `a.txt` and `b.txt` and fails where `file` holds `text`.
pub(super) fn broken(file: &'static str, text: &'static str) -> World {
    let world = world_with_checks(vec![
        ("unit:both", vec!["a.txt", "b.txt"]),
        ("unit:c", vec!["c.txt"]),
    ]);
    world
        .gate
        .broken_by
        .lock()
        .unwrap()
        .push(("unit:both", file, text));
    world
}

const LANDING_TREE: &str = "/ignite-test-trees/landing-1";

/// Caches `outcome` for `unit:both` at the tip, as a run there would have.
fn cache_at_tip(world: &World, outcome: Outcome) {
    let path = Path::new(LANDING_TREE);
    world.git.check_out(path, &world.git.tip_now());
    let key = key(&world.ctx, path, "unit:both", &["a.txt", "b.txt"]);
    store(&world.ctx, &key, outcome);
}

fn checks_runs(world: &World) -> Vec<(PathBuf, Vec<String>)> {
    world.gate.checks_runs.lock().unwrap().clone()
}

/// Another landing broke `unit:both` through `b.txt`, and this ticket edits `a.txt`, so the
/// check's input hash differs between the tip and the landing and the tip has no result.
#[test]
fn a_check_that_fails_at_the_tip_too_is_known_failing_and_its_regression_is_filed() {
    let world = broken("b.txt", "broken");
    world.git.land_other(&[("b.txt", "broken")]);
    let tip = world.git.tip_now();
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply.text.contains(
            "known    1 check left out as known-failing: they fail without this change too: unit:both (tk.1)"
        ),
        "{}",
        reply.text
    );
    let regressions = world.hub.hub.regressions();
    assert_eq!(regressions.len(), 1, "{regressions:?}");
    assert_eq!(regressions[0].check.as_str(), "unit:both");
    assert_eq!(regressions[0].first_bad, tip);
    // The hub records why tip verification missed a check that a landing found failing.
    assert_eq!(
        regressions[0].found_by,
        ignite_core::protocol::hub::FoundBy::Landing
    );
    assert_eq!(
        checks_runs(&world),
        [(PathBuf::from(LANDING_TREE), vec!["unit:both".to_owned()])]
    );
    assert_eq!(world.git.pushes().len(), 1);
}

#[test]
fn a_landing_uses_the_hub_regression_while_the_historical_probe_is_blocked() {
    let world = broken("b.txt", "broken");
    world.enable_regression_routes();
    world.add_landing_tree("landing-2");
    let verified = world.git.tip_now();
    world
        .git
        .repo
        .lock()
        .unwrap()
        .other_tips
        .insert("master".to_owned(), verified.clone());
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.hold("tree-02", "t.2", "local_b", &[("c.txt", "another edit")]);
    world.git.land_other(&[("b.txt", "still passes")]);
    let historical_pass = world.git.tip_now();
    world.git.land_other(&[("b.txt", "broken")]);
    let baseline = world.git.tip_now();

    let first = world.land_as("tree-01", "local_a");
    assert_eq!(first.exit, Exit::Success, "{}", first.text);
    let pending = world.hub.next_landing_attribution().unwrap().unwrap();
    assert_eq!(pending.baseline.report.first_bad, baseline);
    assert_eq!(pending.baseline.report.last_good, verified);
    assert!(pending.baseline.report.search.is_none());
    let open = world.hub.open_regressions().unwrap();
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].ticket, pending.ticket);
    assert_eq!(open[0].check.as_str(), "unit:both");
    let checks_before_probe = checks_runs(&world);
    assert_eq!(checks_before_probe.len(), 1);

    let (verb, server) = attribution_runner(&world);
    let (probe_started, started) = mpsc::channel();
    let (resume, blocked) = mpsc::channel();
    *world.gate.on_historical_check.lock().unwrap() = Some(Box::new(move || {
        probe_started.send(()).unwrap();
        let _ = blocked.recv();
    }));

    let mut active = None;
    verb.drive(&world.ctx, &server, &mut active).unwrap();
    started.recv_timeout(Duration::from_secs(10)).unwrap();
    let (handle, _) = server.running_internal(attribution::NAME).unwrap();
    let activity = server.steps().by_handle(&handle).unwrap();
    let unrelated = world.land_as("tree-02", "local_b");
    assert_eq!(unrelated.exit, Exit::Success, "{}", unrelated.text);
    assert!(
        unrelated.text.contains(pending.ticket.as_str()),
        "{}",
        unrelated.text
    );
    assert_eq!(world.git.pushes().len(), 2);
    assert_eq!(checks_runs(&world), checks_before_probe);

    world
        .hub
        .attribution_status_down
        .store(true, Ordering::SeqCst);
    assert!(matches!(
        verb.drive(&world.ctx, &server, &mut active),
        Err(Error::Unreachable(_))
    ));
    assert!(!activity.stop_requested());
    world
        .hub
        .attribution_status_down
        .store(false, Ordering::SeqCst);
    verb.drive(&world.ctx, &server, &mut active).unwrap();
    assert!(!activity.stop_requested());
    assert_eq!(
        world.hub.next_landing_attribution().unwrap(),
        Some(pending.clone())
    );

    resume.send(()).unwrap();
    let Waited::Done(reply) = server.handles().wait(&handle, 10, None) else {
        panic!("the active search must finish");
    };
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    verb.drive(&world.ctx, &server, &mut active).unwrap();
    assert!(active.is_none());
    assert_eq!(world.hub.next_landing_attribution().unwrap(), None);
    let db = world.hub.regression_db.lock().unwrap();
    let db = db.as_ref().unwrap();
    let comments = ignite_store::hub::tickets::comments(db, pending.ticket.as_str()).unwrap();
    assert!(comments.iter().any(|comment| {
        comment
            .text
            .contains("The culprit search for unit:both finished.")
            && comment.text.contains(historical_pass.as_str())
    }));
}

#[test]
fn closing_a_regression_stops_its_waiting_probe_and_returns_its_tree_and_cores() {
    let world = broken("b.txt", "broken");
    world.enable_regression_routes();
    world.add_landing_tree("landing-2");
    let verified = world.git.tip_now();
    world
        .git
        .repo
        .lock()
        .unwrap()
        .other_tips
        .insert("master".to_owned(), verified);
    world.git.land_other(&[("b.txt", "still passes")]);
    world.git.land_other(&[("b.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    let landing = world.land_as("tree-01", "local_a");
    assert_eq!(landing.exit, Exit::Success, "{}", landing.text);
    let pending = world.hub.next_landing_attribution().unwrap().unwrap();

    let scheduler = Arc::new(Scheduler::new(
        Limits {
            cores: 6,
            reserved: 0,
            tip_build: 0,
            floor: Floor::default(),
            one_session: false,
            resources: [("probe".to_owned(), 1)].into(),
        },
        world.clock.clone(),
        Arc::new(ignite_os::Native),
    ));
    let (probe_started, started) = mpsc::channel();
    let probe_scheduler = scheduler.clone();
    *world.gate.on_historical_check.lock().unwrap() = Some(Box::new(move || {
        let request = GrantRequest {
            class: Class::Tip,
            cores: 2,
            resources: vec!["probe".to_owned()],
            memory_mb: None,
            shrinks: false,
            grows: false,
            cores_file: None,
            reserve: None,
            priority_ticket: None,
            urgency: None,
            run: false,
            beside: None,
        };
        let grant = probe_scheduler.try_acquire(&request).unwrap();
        let started = Cell::new(false);
        let queued = probe_scheduler.acquire_until(&request, &|| {
            if !started.replace(true) {
                probe_started.send(()).unwrap();
            }
            steps::stop_requested()
        });
        probe_scheduler.release(&grant);
        assert!(queued.is_none(), "the waiting command must be cancelled");
    }));

    let (verb, server) = attribution_runner(&world);
    let request = AttributionVerb::request(&world.ctx, &pending).unwrap();
    let handle = server.start_internal(verb.clone(), request);
    started.recv_timeout(Duration::from_secs(10)).unwrap();
    assert_eq!(world.trees.landing.lock().unwrap().len(), 1);
    let admission = scheduler.status();
    assert_eq!(admission.granted, 2);
    assert_eq!(admission.resources[0].waiting, 1);
    {
        let mut db = world.hub.regression_db.lock().unwrap();
        let closed = ignite_store::hub::batch::apply(
            db.as_mut().unwrap(),
            &BatchRequest {
                ops: vec![Operation::Close {
                    id: pending.ticket.to_string(),
                    reason: "repair landed".to_owned(),
                    include_ready: false,
                }],
                ..BatchRequest::default()
            },
            "operator",
            "m-1",
            world.clock.now(),
        )
        .unwrap();
        assert!(matches!(
            closed,
            ignite_store::hub::batch::BatchOutcome::Applied(_)
        ));
    }

    // Recover the running assignment from its saved request without a loop's in-memory state.
    let mut active = None;
    verb.drive(&world.ctx, &server, &mut active).unwrap();
    let Waited::Done(reply) = server.handles().wait(&handle, 10, None) else {
        panic!("the retired search must stop");
    };
    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert!(reply.text.starts_with("stopped"), "{}", reply.text);
    assert_eq!(world.trees.landing.lock().unwrap().len(), 2);
    let admission = scheduler.status();
    assert_eq!(admission.granted, 0);
    assert_eq!(admission.resources[0].waiting, 0);
    verb.drive(&world.ctx, &server, &mut active).unwrap();
    assert!(active.is_none());
}

/// A full emergency pauses heavy work, so the daemon's main loop starts no queued historical
/// attribution while one is in force, and starts it once the emergency ends. During an
/// incident the daemon once started an attribution 13 minutes after a full emergency began.
#[test]
fn a_queued_attribution_waits_for_a_full_emergency_to_end() {
    use ignite_core::ids::{MachineId, SessionId, TicketId};
    use ignite_core::protocol::emergency::{Emergency, EmergencyScope};

    let world = broken("b.txt", "broken");
    world.enable_regression_routes();
    world.add_landing_tree("landing-2");
    let verified = world.git.tip_now();
    world
        .git
        .repo
        .lock()
        .unwrap()
        .other_tips
        .insert("master".to_owned(), verified);
    world.git.land_other(&[("b.txt", "still passes")]);
    world.git.land_other(&[("b.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    let landing = world.land_as("tree-01", "local_a");
    assert_eq!(landing.exit, Exit::Success, "{}", landing.text);
    assert!(world.hub.next_landing_attribution().unwrap().is_some());

    let emergencies = Arc::new(crate::emergency::Emergencies::new(
        world.clock.clone(),
        None,
    ));
    emergencies.heard(Some(Emergency {
        ticket: TicketId::new("TINC1").unwrap(),
        session: SessionId::new("local_ic").unwrap(),
        machine: MachineId::new("m-2").unwrap(),
        declared_at: world.clock.now(),
        renewed_at: world.clock.now(),
        scope: EmergencyScope::All,
        allowed: Vec::new(),
        until_master_holds: None,
    }));
    let (verb, mut server) = attribution_runner(&world);
    server.enforce_emergency(emergencies.clone());
    let mut active = None;
    verb.drive(&world.ctx, &server, &mut active).unwrap();
    assert!(active.is_none());
    assert!(server.running_internal(attribution::NAME).is_none());

    emergencies.heard(None);
    verb.drive(&world.ctx, &server, &mut active).unwrap();
    assert!(
        active.is_some(),
        "the search starts once the emergency ends"
    );
}

pub(super) fn attribution_runner(world: &World) -> (Arc<AttributionVerb>, Server) {
    let verb = Arc::new(AttributionVerb {
        landing: world.landing.clone(),
        landing_trees: 2,
    });
    let db = ignite_store::local::open_in_memory().unwrap();
    let server = Server::with_steps(
        world.ctx.clone(),
        Registry::default(),
        Some(Arc::new(Mutex::new(db))),
        Arc::new(Steps::new(world.clock.clone())),
    )
    .unwrap();
    (verb, server)
}

#[test]
fn a_fix_landed_during_the_gate_prevents_a_report_against_the_old_tip() {
    for mode in [LandMode::Strict, LandMode::Verdict] {
        let mut world = broken("b.txt", "broken");
        world.ctx.config.land.mode = mode;
        world.git.land_other(&[("b.txt", "broken")]);
        world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);

        let git = world.git.clone();
        world.queue_hook(move || git.land_other(&[("b.txt", "fixed")]));

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert!(world.hub.hub.regressions().is_empty());
        assert_eq!(world.git.pushes().len(), 1);
    }
}

/// A world whose `unit:both` also reads the directory `lib`, and fails on `staging` through a
/// file in it.
fn broken_in_directory(mode: LandMode) -> World {
    let mut world = world_with_checks(vec![("unit:both", vec!["a.txt", "lib"])]);
    world.ctx.config.land.mode = mode;
    let broken = ("unit:both", "lib/deep/b.txt", "broken");
    world.gate.broken_by.lock().unwrap().push(broken);
    world.git.land_other(&[("lib/deep/b.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world
}

#[test]
fn a_fix_inside_an_input_directory_prevents_a_report_against_the_old_tip() {
    for mode in [LandMode::Strict, LandMode::Verdict] {
        let world = broken_in_directory(mode);
        let git = world.git.clone();
        world.queue_hook(move || git.land_other(&[("lib/deep/b.txt", "fixed")]));

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{mode:?}: {}", reply.text);
        assert!(world.hub.hub.regressions().is_empty(), "{mode:?}");
        assert_eq!(world.git.pushes().len(), 1);
    }
}

/// Every run of the check is met by a commit that changes another file of the directory it
/// reads. The landing compares the check again for the first one only, and then files it.
#[test]
fn a_directory_that_every_commit_changes_does_not_make_the_landing_chase_the_tip() {
    for mode in [LandMode::Strict, LandMode::Verdict] {
        let world = broken_in_directory(mode);
        let commits = Arc::new(AtomicU32::new(0));
        let (hub, git, count) = (world.hub.clone(), world.git.clone(), commits.clone());
        // Another machine cannot land while this landing holds the lease.
        let land = move || {
            hub.other_takes("staging", || {
                let n = count.fetch_add(1, Ordering::SeqCst);
                git.land_other(&[("lib/other.txt", &format!("edit {n}"))]);
            });
        };
        world.queue_hook(land.clone());
        world.gate.during_recheck(land);

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{mode:?}: {}", reply.text);
        assert_eq!(world.hub.hub.regressions().len(), 1, "{mode:?}");
        // The gate, and the gate without the check. Strict mode runs it once more on the
        // tip it pushes onto, carrying over what passed.
        let gates = world.gate.judged.lock().unwrap().len();
        assert!(gates <= 3, "{mode:?}: {gates} gates\n{}", reply.text);
        assert_eq!(world.git.pushes().len(), 1);
    }
}

#[test]
fn an_unrelated_landing_during_the_gate_still_files_and_excuses_the_baseline_failure() {
    for mode in [LandMode::Strict, LandMode::Verdict] {
        let mut world = broken("b.txt", "broken");
        world.ctx.config.land.mode = mode;
        world.git.land_other(&[("b.txt", "broken")]);
        world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);

        let git = world.git.clone();
        world.queue_hook(move || git.land_other(&[("c.txt", "unrelated")]));

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert_eq!(world.hub.hub.regressions().len(), 1);
        assert_eq!(world.hub.hub.regressions()[0].check.as_str(), "unit:both");
        assert_eq!(world.git.pushes().len(), 1);
    }
}

/// Another landing edits the failing check's input while the gate runs and leaves it failing,
/// so the comparison at the tip the landing was rebased onto cannot be filed. The landing
/// compares the check again at the new tip and files it there, rather than rebasing and running
/// its whole gate again: a cloud landing once lost 6 hours to such rebases while `staging`
/// kept moving. A landing by verdict leaves the check to its replay instead (see
/// `tests/verdict/moving_tip.rs`).
#[test]
fn a_tip_that_moves_during_the_comparison_is_compared_again_without_another_gate() {
    let world = broken("b.txt", "broken");
    world
        .gate
        .broken_by
        .lock()
        .unwrap()
        .push(("unit:both", "b.txt", "still broken"));
    world.git.land_other(&[("b.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    let git = world.git.clone();
    world.queue_hook(move || git.land_other(&[("b.txt", "still broken")]));

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let regressions = world.hub.hub.regressions();
    assert_eq!(regressions.len(), 1, "{regressions:?}");
    // Filed at the tip the other landing made, which the pushed commit sits on.
    let moved = world.git.parent_of(&world.git.tip_now()).unwrap();
    assert_eq!(regressions[0].first_bad, moved);
    assert_eq!(
        checks_runs(&world),
        [
            (PathBuf::from(LANDING_TREE), vec!["unit:both".to_owned()]),
            (PathBuf::from(LANDING_TREE), vec!["unit:both".to_owned()]),
        ]
    );
    // The first gate, the same gate again with `unit:both` left out as known to fail, and the
    // gate of the next pass, since the pushed commit has to sit on the new tip.
    let judged = world.gate.judged.lock().unwrap().clone();
    assert_eq!(judged.len(), 3, "{judged:?}\n{}", reply.text);
    assert_eq!(world.git.pushes().len(), 1);
}

#[test]
fn a_moved_tip_that_touches_a_failing_input_carries_unaffected_passing_families() {
    for mode in [LandMode::Strict, LandMode::Verdict] {
        let mut world = world_with_checks(vec![
            ("unit:both", vec!["a.txt", "b.txt"]),
            ("other:ok", vec!["d.txt"]),
        ]);
        world
            .gate
            .broken_by
            .lock()
            .unwrap()
            .push(("unit:both", "b.txt", "broken"));
        world.ctx.config.land.mode = mode;
        world.git.land_other(&[("b.txt", "broken")]);
        world.hold(
            "tree-01",
            "t.1",
            "local_a",
            &[("a.txt", "mine"), ("d.txt", "mine")],
        );

        let git = world.git.clone();
        world.queue_hook(move || git.land_other(&[("b.txt", "fixed")]));

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert!(world.hub.hub.regressions().is_empty());
        assert_eq!(world.git.pushes().len(), 1);
        // `other` reads nothing that landed, so it runs once. Strict mode carries it over the
        // rebase, and a landing by verdict keeps its gate and runs `unit:both` on the replay.
        let kept = match mode {
            LandMode::Strict => "carried  1 family",
            LandMode::Verdict => "recheck  unit:both passed on",
        };
        assert!(reply.text.contains(kept), "{mode:?}: {}", reply.text);
    }
}

#[test]
fn a_failure_cached_at_the_tip_makes_the_check_known_failing_without_running_it_there() {
    let world = broken("b.txt", "broken");
    world.git.land_other(&[("b.txt", "broken")]);
    cache_at_tip(&world, Outcome::Fail);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("unit:both (tk.1)"), "{}", reply.text);
    assert_eq!(world.hub.hub.regressions().len(), 1);
    assert_eq!(
        checks_runs(&world),
        [(PathBuf::from(LANDING_TREE), Vec::new())]
    );
}

#[test]
fn each_retry_reports_only_the_last_refusal_and_keeps_the_gap_out_of_the_gate() {
    let world = broken("a.txt", "mine");
    *world.hub.comparison_db.lock().unwrap() = Some(ignite_store::hub::open_in_memory().unwrap());
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);

    let first = super::resumed::run(&world, "L-1");
    assert_eq!(first.exit, Exit::CheckFailed, "{}", first.text);
    for (handle, prior, gap) in [("L-2", "L-1", 620.0), ("L-3", "L-2", 25.0)] {
        world.clock.advance(gap);
        let reply = super::resumed::run(&world, handle);
        assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
        assert_eq!(reply.text.matches("retry    ").count(), 1, "{}", reply.text);
        let landing = &reply.json.unwrap()["landing"];
        assert_eq!(landing["retry"]["gap_s"], gap);
        let refusal = &landing["retry"]["refusal"];
        assert_eq!(refusal["handle"], prior);
        assert_eq!(refusal["checks"][0], "unit:both");
        assert!(refusal["reason"].as_str().unwrap().contains("passes at"));
        assert_eq!(landing["took_s"], 0.0);
        assert_eq!(landing["verification_waits"], serde_json::json!([]));
    }
    assert_eq!(checks_runs(&world).len(), 1);
    assert!(world.git.pushes().is_empty());

    world.clock.advance(45.0);
    world.git.commit_on(
        Path::new("/ignite-test-trees/tree-01"),
        &[("a.txt", "fixed")],
    );
    let landed = super::resumed::run(&world, "L-4");
    assert_eq!(landed.exit, Exit::Success, "{}", landed.text);
    let landing = &landed.json.unwrap()["landing"];
    assert_eq!(landing["retry"]["gap_s"], 45.0);
    assert_eq!(landing["retry"]["refusal"]["handle"], "L-3");
    assert_eq!(landing["took_s"], 0.0);
    assert_eq!(landing["since_first_gate_s"], 690.0);
    assert_eq!(landing["verification_waits"], serde_json::json!([]));
}

#[test]
fn a_check_that_passes_at_the_tip_still_refuses_the_landing() {
    let world = broken("a.txt", "mine");
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(reply.text.contains("unit:both passes at"), "{}", reply.text);
    assert!(
        reply.text.contains("so the failure is this change's"),
        "{}",
        reply.text
    );
    assert!(world.hub.hub.regressions().is_empty());
    assert_eq!(
        checks_runs(&world),
        [(PathBuf::from(LANDING_TREE), vec!["unit:both".to_owned()])]
    );
    assert!(world.git.pushes().is_empty());
}

/// Comparing a failing check at the tip leases the landing tree that built the most of the
/// products the check's family needs, not whichever tree is free, so the comparison builds
/// incrementally. The check's family (`unit`) is not declared `builds = true`.
#[test]
fn the_tip_comparison_leases_the_tree_that_built_the_failing_checks_products() {
    let world = broken("a.txt", "mine");
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(reply.text.contains("unit:both passes at"), "{}", reply.text);
    assert_eq!(
        *world.trees.products.lock().unwrap(),
        [vec!["unit-build".to_owned()]]
    );
}

#[test]
fn a_pass_cached_at_the_tip_refuses_the_landing_without_running_the_check_there() {
    let world = broken("a.txt", "mine");
    cache_at_tip(&world, Outcome::Pass);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(reply.text.contains("unit:both passes at"), "{}", reply.text);
    assert!(world.hub.hub.regressions().is_empty());
    assert_eq!(
        checks_runs(&world),
        [(PathBuf::from(LANDING_TREE), Vec::new())]
    );
}

#[test]
fn an_inconclusive_baseline_keeps_the_failure_unexcused() {
    let world = broken("a.txt", "mine");
    cache_at_tip(&world, Outcome::Incomplete);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(
        reply
            .text
            .contains("unit:both has no conclusive result at the base"),
        "{}",
        reply.text
    );
    assert!(world.hub.hub.regressions().is_empty());
    assert!(world.git.pushes().is_empty());
}

/// The landing gates in the machine's only landing tree, so it checks the tip out there for the
/// comparison and the rebased commit again before the gate runs once more.
#[test]
fn with_no_free_landing_tree_the_landing_compares_in_its_own_and_moves_it_back() {
    let world = broken("b.txt", "broken");
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.land_other(&[("b.txt", "broken")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("unit:both (tk.1)"), "{}", reply.text);
    assert_eq!(
        checks_runs(&world),
        [(PathBuf::from(LANDING_TREE), vec!["unit:both".to_owned()])]
    );
    let pushes = world.git.pushes();
    assert_eq!(pushes.len(), 1);
    let checked_out = world.git.repo.lock().unwrap().checked_out[Path::new(LANDING_TREE)].clone();
    assert_eq!(checked_out, pushes[0].1);
}

/// A cloud session's landing posts each pass that ended without landing on its ticket, so the
/// fleet can read why the landing still runs without the session's transcript.
#[test]
fn a_cloud_landing_comments_why_each_pass_ended() {
    let mut world = world_with_checks(vec![("unit:both", vec!["a.txt", "b.txt"])]);
    world.ctx.config.land.mode = LandMode::Verdict;
    world.ctx.machine = "cloud-cse_test".parse().unwrap();
    world
        .hub
        .hub
        .insert_ticket(super::ticket_titled("t.1", "Delete unread tokens"));
    world
        .gate
        .incomplete_family_by
        .lock()
        .unwrap()
        .push(("unit", "b.txt", "no-calibration"));
    world.git.land_other(&[("b.txt", "no-calibration")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.land_other(&[("b.txt", "fixed")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let comments: Vec<(String, String)> = world
        .hub
        .hub
        .batches()
        .into_iter()
        .flat_map(|batch| batch.ops)
        .filter_map(|op| match op {
            Operation::Comment { id, text } => Some((id, text)),
            _ => None,
        })
        .collect();
    assert_eq!(comments.len(), 1, "{comments:?}");
    assert_eq!(comments[0].0, "t.1");
    assert!(
        comments[0]
            .1
            .starts_with("Landing pass 1 (by verdict) took 0 s and ended without landing: ")
            && comments[0]
                .1
                .contains("older than the tip: unit; rebasing onto staging")
            && comments[0].1.ends_with("Pass 2 starts now."),
        "{}",
        comments[0].1
    );
}

#[test]
fn an_incomplete_family_at_an_older_base_rebases_onto_staging_and_lands() {
    let mut world = world_with_checks(vec![("unit:both", vec!["a.txt", "b.txt"])]);
    world.ctx.config.land.mode = LandMode::Verdict;
    world
        .gate
        .incomplete_family_by
        .lock()
        .unwrap()
        .push(("unit", "b.txt", "bad-list"));
    world.git.land_other(&[("b.txt", "bad-list")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.land_other(&[("b.txt", "fixed")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(world.hub.hub.regressions().is_empty());
    assert_eq!(world.git.pushes().len(), 1);
    assert_eq!(world.gate.passes.lock().unwrap().len(), 2);
}

/// A world whose gate fails `unit:new`, a check of a card the ticket adds: the tip, where
/// `b.txt` still holds `no card`, does not have it.
fn adding_a_card() -> World {
    let world = world_with_checks(vec![
        ("unit:both", vec!["a.txt"]),
        ("unit:new", vec!["b.txt"]),
    ]);
    world.git.land_other(&[("b.txt", "no card")]);
    let absent = ("unit:new", "b.txt", "no card");
    world.gate.absent_by.lock().unwrap().push(absent);
    world
        .gate
        .failing
        .lock()
        .unwrap()
        .insert("unit:new".to_owned());
    world
}

/// Every check that a comparison ran in a landing tree.
fn compared(world: &World) -> Vec<String> {
    let runs = checks_runs(world);
    runs.into_iter().flat_map(|(_, checks)| checks).collect()
}

#[test]
fn a_failing_check_of_a_card_the_change_adds_refuses_without_running_the_tip() {
    let world = adding_a_card();
    world.hold("tree-01", "t.1", "local_a", &[("b.txt", "the card")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(
        reply.text.contains("unit:new not at ") && reply.text.contains("new or renamed"),
        "{}",
        reply.text
    );
    assert!(compared(&world).is_empty(), "{:?}", compared(&world));
    assert!(world.hub.hub.regressions().is_empty());
}

/// The existing check fails on the tip too, so it is compared and filed all the same.
#[test]
fn an_existing_check_beside_a_new_one_is_still_compared() {
    let world = adding_a_card();
    world.git.land_other(&[("a.txt", "broken")]);
    let broken = ("unit:both", "a.txt", "broken");
    world.gate.broken_by.lock().unwrap().push(broken);
    world.hold("tree-01", "t.1", "local_a", &[("b.txt", "the card")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(reply.text.contains("unit:new not at "), "{}", reply.text);
    assert_eq!(compared(&world), ["unit:both"]);
    let regressions = world.hub.hub.regressions();
    assert_eq!(regressions.len(), 1, "{regressions:?}");
    assert_eq!(regressions[0].check.as_str(), "unit:both");
}
