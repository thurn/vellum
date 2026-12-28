//! The selected checks on verdict replays that combine edits to the same path.

use ignite_core::protocol::hub::RunStage;
use std::path::PathBuf;
use std::sync::atomic::Ordering;

use ignite_core::protocol::client::Exit;
use ignite_core::protocol::{Class, Outcome};
use ignite_core::traits::{Clock, Hub};

use super::super::fakes::edits;
use super::{World, base_of, broken_b, checked_out, in_verdict_mode, store_verdict, world};
use crate::checks::{BatchCallbacks, RunOptions, tip_test_runner};
use crate::land::Rebased;
use crate::land::attribution;
use crate::land::base::Pass;
use crate::land::env::{GateTree, LandGate, LandTrees};
use crate::land::possibly_fixed::Doubted;
use crate::tip::{CheckTipWork, TipWork};

const OTHER_EDIT: &str = "top\nseparator\nextra bottom\nbottom\n";
const BOTH_EDITS: &str = "top\nextra top\nseparator\nextra bottom\nbottom\n";

fn recheck_world(check: &str) -> World {
    let mut world = in_verdict_mode(world());
    world.ctx.config.land.recheck_on_overlap = vec![check.parse().unwrap()];
    world
}

fn hold_one_edit(world: &World) {
    world.hold(
        "tree-01",
        "t.1",
        "local_a",
        &[("a.txt", "top\nextra top\nseparator\nbottom\n")],
    );
}

fn overlapping_replay(check: &str) -> World {
    let world = recheck_world(check);
    world
        .git
        .land_other(&[("a.txt", "top\nseparator\nbottom\n")]);
    hold_one_edit(&world);
    world.git.land_other(&[("a.txt", OTHER_EDIT)]);
    queue_merged_file(&world);
    world
}

fn queue_merged_file(world: &World) {
    world
        .git
        .repo
        .lock()
        .unwrap()
        .replay_merges
        .push_back(edits(&[("a.txt", BOTH_EDITS)]));
}

#[test]
fn separately_passing_edits_that_fail_after_replay_leave_staging_alone() {
    let world = overlapping_replay("unit:a");
    world
        .gate
        .broken_by
        .lock()
        .unwrap()
        .push(("unit:a", "a.txt", BOTH_EDITS));
    let tip = world.git.tip_now();
    let head = checked_out(&world);
    let tree = GateTree {
        tree: "probe".parse().unwrap(),
        path: PathBuf::from("/ignite-test-trees/probe"),
    };
    let options = RunOptions {
        verb: "test".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        rerun: false,
        ticket: None,
        session: None,
        reserve: None,
    };
    for commit in [&head, &tip] {
        world.git.check_out(&tree.path, commit);
        let checked = world.gate.run_checks(
            &world.ctx,
            &tree,
            &world.ctx.config.land.recheck_on_overlap,
            &options,
        );
        assert_eq!(checked[0].outcome, Outcome::Pass);
    }

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert_eq!(world.gate.judged.lock().unwrap().len(), 1);
    assert_eq!(reply.json.unwrap()["failures"][0]["check"], "unit:a");
    assert!(reply.text.contains("passes on staging"), "{}", reply.text);
    assert_eq!(world.git.tip_now(), tip);
    assert_eq!(checked_out(&world), head);
    assert!(world.git.pushes().is_empty());
    assert!(world.landings().is_empty());
    assert!(world.landing.records.all().unwrap().is_empty());
    assert!(world.hub.hub.regressions().is_empty());
}

/// The merge driver combines two edits to a source file. Check the merged file before
/// building, using the usual comparison when staging already has the same failure.
#[test]
fn a_merged_source_check_precedes_the_independent_replay_build() {
    for (merged_fails, base_fails) in [(false, false), (true, false), (true, true)] {
        let mut world = in_verdict_mode(super::world_with_checks(vec![
            ("lint:size", vec!["a.txt"]),
            ("unit:workspace", vec!["a.txt"]),
        ]));
        world.ctx.config.land.recheck_on_overlap = vec!["lint:size".parse().unwrap()];
        world.ctx.config.land.recheck_builds = true;
        world.gate.builds.lock().unwrap().push("unit");
        world
            .git
            .land_other(&[("a.txt", "top\nseparator\nbottom\n")]);
        hold_one_edit(&world);
        store_verdict(&world, &base_of(&world));
        world.git.land_other(&[("a.txt", OTHER_EDIT)]);
        queue_merged_file(&world);
        if merged_fails {
            world
                .gate
                .broken_by
                .lock()
                .unwrap()
                .push(("lint:size", "a.txt", BOTH_EDITS));
        }
        if base_fails {
            world
                .gate
                .broken_by
                .lock()
                .unwrap()
                .push(("lint:size", "a.txt", OTHER_EDIT));
        }

        let reply = world.land_as("tree-01", "local_a");

        let runs = world.gate.checks_runs.lock().unwrap();
        let checks: Vec<_> = runs.iter().map(|(_, checks)| checks.as_slice()).collect();
        if !merged_fails {
            assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
            assert_eq!(checks, [&["lint:size"][..], &["unit:workspace"][..]]);
        } else if base_fails {
            assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
            assert!(
                reply.text.contains("lint:size already fails on staging"),
                "{}",
                reply.text
            );
            assert_eq!(
                checks,
                [
                    &["lint:size"][..],
                    &["lint:size"][..],
                    &["unit:workspace"][..]
                ]
            );
        } else {
            assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
            assert!(reply.text.contains("passes on staging"), "{}", reply.text);
            assert_eq!(checks, [&["lint:size"][..], &["lint:size"][..]]);
            assert!(world.git.pushes().is_empty());
        }
    }
}

/// Two changes that add to one place of `a.txt` used to conflict. The worker then rebased the
/// ticket tree, which built everything again at the new base. When a merge driver merges the file,
/// the landing gates in the tree where it stands and only rechecks the replayed commit.
#[test]
fn additions_that_a_merge_driver_merges_leave_the_ticket_tree_its_base_and_its_builds() {
    let ticket = std::path::Path::new("/ignite-test-trees/tree-01");
    for merges in [false, true] {
        let world = overlapping_replay("unit:a");
        if !merges {
            let mut repo = world.git.repo.lock().unwrap();
            repo.conflicts
                .insert(ticket.to_owned(), vec!["a.txt".to_owned()]);
        }
        let (base, head) = (base_of(&world), checked_out(&world));
        let tip = world.git.tip_now();
        assert_ne!(base, tip);

        let reply = world.land_as("tree-01", "local_a");

        if !merges {
            assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
            assert!(reply.text.contains("git rebase"), "{}", reply.text);
            assert!(world.git.pushes().is_empty());
            continue;
        }
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        // One gate, in the ticket tree, whose commit and base never changed.
        let judged = world.gate.judged.lock().unwrap();
        assert_eq!(judged.len(), 1);
        assert_eq!(judged[0].0, ticket);
        assert_eq!(checked_out(&world), head);
        // The check of the merged file ran on the replayed commit, in another tree.
        let runs = world.gate.checks_runs.lock().unwrap();
        assert_eq!(runs.len(), 1);
        assert_ne!(runs[0].0, ticket);
        assert_eq!(runs[0].1, ["unit:a"]);
        let pushes = world.git.pushes();
        assert_eq!(world.git.parent_of(&pushes[0].1), Some(tip));
    }
}

#[test]
fn attribution_and_tip_checks_leave_a_tree_for_the_exact_replay_recheck() {
    let world = overlapping_replay("unit:a");
    world.add_landing_tree("landing-2");
    world.add_landing_tree("landing-3");
    let head = checked_out(&world);
    let tip = world.git.tip_now();
    let attribution = world
        .trees
        .lease_landing_keeping(attribution::NAME, &tip, 1)
        .unwrap()
        .unwrap();
    let (ctx, checks) = tip_test_runner();
    let work = CheckTipWork {
        checks,
        trees: world.trees.clone(),
        landing_trees: 3,
        tree_wait: crate::tip::TreeWait::default(),
        round_tree: crate::tip::RoundTree::default(),
    };
    let callbacks = BatchCallbacks {
        pair: None,
        claim: &|_| {
            assert_eq!(world.trees.held.lock().unwrap().len(), 2);
            assert!(work.cached_checks(&ctx, &tip).unwrap().is_none());

            let reply = world.land_as("tree-01", "local_a");

            assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
            assert!(reply.text.contains("unit:a passed"), "{}", reply.text);
            let runs = world.gate.checks_runs.lock().unwrap();
            assert_eq!(runs.len(), 1);
            assert_eq!(runs[0].0, PathBuf::from("/ignite-test-trees/landing-1"));
            assert_eq!(runs[0].1, ["unit:a"]);
            let pushes = world.git.pushes();
            assert_eq!(pushes.len(), 1);
            assert_eq!(
                world.git.repo.lock().unwrap().checked_out[&runs[0].0],
                pushes[0].1
            );
            assert_eq!(checked_out(&world), head);
            true
        },
        failed: &|_| {},
        stop: None,
        passed: &|_| {},
    };
    let batch_tree = work
        .lease_batch_tree(&ctx, &tip, &["unit".to_owned()])
        .unwrap()
        .unwrap();
    let (runs, ran) = work.run_batches(
        &ctx,
        crate::tip::BatchTarget {
            commit: &tip,
            tree: Some(batch_tree.id()),
        },
        "unit",
        &[(0, vec!["unit:a".parse().unwrap()])],
        &callbacks,
        true,
    );

    assert_eq!(ran, 1);
    assert_eq!(runs[0].outcome, Outcome::Pass);
    drop(batch_tree);
    world
        .trees
        .release_landing(&attribution.tree, Some(&tip))
        .unwrap();
}

#[test]
fn a_configured_check_is_skipped_on_the_gated_base_and_on_disjoint_replays() {
    for disjoint in [false, true] {
        let world = recheck_world("unit:a");
        hold_one_edit(&world);
        store_verdict(&world, &world.git.tip_now());
        if disjoint {
            world.git.land_other(&[("c.txt", "other")]);
        }

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert!(world.gate.checks_runs.lock().unwrap().is_empty());
        assert!(world.trees.leased.lock().unwrap().is_empty());
        assert_eq!(world.git.pushes().len(), 1);
    }
}

#[test]
fn a_rejected_push_checks_the_replacement_overlapping_replay() {
    let world = overlapping_replay("unit:both");
    store_verdict(&world, &base_of(&world));
    queue_merged_file(&world);
    world
        .git
        .landed_before_push
        .lock()
        .unwrap()
        .push_back(vec![("b.txt", "new input")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(reply.json.unwrap()["passes"], 2);
    let runs = world.gate.checks_runs.lock().unwrap();
    assert_eq!(runs.len(), 2);
    assert!(runs.iter().all(|(_, checks)| checks == &["unit:both"]));
    let pushes = world.git.pushes();
    assert_eq!(pushes.len(), 1);
    assert_eq!(
        world.git.repo.lock().unwrap().checked_out[&runs[1].0],
        pushes[0].1
    );
}

#[test]
fn a_missing_replay_result_refuses_the_push_and_names_the_check() {
    let world = overlapping_replay("unit:missing");
    let tip = world.git.tip_now();

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    let failures = &reply.json.as_ref().unwrap()["failures"];
    assert_eq!(failures[0]["check"], "unit:missing");
    assert_eq!(failures[0]["outcome"], "incomplete");
    assert_eq!(world.git.tip_now(), tip);
    assert!(world.git.pushes().is_empty());
}

#[test]
fn a_replay_check_that_already_fails_on_staging_is_filed_against_its_parent() {
    let world = overlapping_replay("unit:a");
    world.gate.broken_by.lock().unwrap().extend([
        ("unit:a", "a.txt", BOTH_EDITS),
        ("unit:a", "a.txt", OTHER_EDIT),
    ]);
    let tip = world.git.tip_now();

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply.text.contains("unit:a already fails on staging"),
        "{}",
        reply.text
    );
    let reports = world.hub.hub.regressions();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].first_bad, tip);
    assert_eq!(world.git.pushes().len(), 1);
}

#[test]
fn a_failed_regression_filing_on_replay_reports_the_hub_error_and_can_be_retried() {
    let world = overlapping_replay("unit:a");
    world.enable_regression_routes();
    let verified = base_of(&world);
    world
        .git
        .repo
        .lock()
        .unwrap()
        .other_tips
        .insert("master".to_owned(), verified);
    world.gate.broken_by.lock().unwrap().extend([
        ("unit:a", "a.txt", BOTH_EDITS),
        ("unit:a", "a.txt", OTHER_EDIT),
    ]);
    let tip = world.git.tip_now();
    world
        .hub
        .landing_regression_down
        .store(true, Ordering::SeqCst);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(reply.text.contains("unit:a"), "{}", reply.text);
    assert!(
        reply.text.contains("regression write timed out"),
        "{}",
        reply.text
    );
    assert!(
        reply.text.contains("retry filing the staging regressions"),
        "{}",
        reply.text
    );
    assert!(world.git.pushes().is_empty());
    assert_eq!(world.git.tip_now(), tip);

    world
        .hub
        .landing_regression_down
        .store(false, Ordering::SeqCst);
    queue_merged_file(&world);
    let retried = world.land_as("tree-01", "local_a");

    assert_eq!(retried.exit, Exit::Success, "{}", retried.text);
    let filed = world.hub.next_landing_attribution().unwrap().unwrap();
    assert_eq!(filed.baseline.report.first_bad, tip);
    assert_eq!(world.git.pushes().len(), 1);
}

/// A check of a build family passed on the first replay. The commit that takes the push changes
/// nothing the check reads, but may change its key, as an edit of its command does. The check is
/// then run again instead of answered from that pass.
#[test]
fn a_replays_pass_is_kept_only_while_no_commit_may_have_changed_its_key() {
    for (rekeys, runs) in [(false, 1), (true, 2)] {
        let world = super::turn::gated();
        if rekeys {
            let mut rules = world.gate.rekeyed_by.lock().unwrap();
            rules.push(("unit:both", "d.txt"));
        }
        let mut before = world.git.landed_before_push.lock().unwrap();
        before.push_back(vec![("d.txt", "settings")]);
        drop(before);

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert_eq!(reply.json.unwrap()["passes"], 2);
        let asked = world.gate.replayed_checks.lock().unwrap();
        let asked = asked.iter().filter(|checks| !checks.is_empty()).count();
        assert_eq!(asked, runs);
    }
}

/// Holds the only landing tree for another holder, as another landing's gate or a tip round
/// does, and makes the landing's pauses free it after `free_after` seconds of waiting.
pub(super) fn landing_tree_busy_for(world: &mut World, free_after: Option<f64>) {
    let tip = world.git.tip_now();
    let busy = world
        .trees
        .lease_landing("someone-else", &tip)
        .unwrap()
        .unwrap();
    let trees = world.trees.clone();
    let clock = world.clock.clone();
    let waited = std::sync::Mutex::new(0.0);
    world.landing = std::sync::Arc::new(crate::land::Landing {
        trees: world.trees.clone(),
        gate: world.gate.clone(),
        records: world.landing.records.clone(),
        express: None,
        format: None,
        pause: std::sync::Arc::new(move |seconds| {
            clock.advance(seconds);
            let mut waited = waited.lock().unwrap();
            *waited += seconds;
            if free_after.is_some_and(|after| *waited >= after) {
                let _ = trees.release_landing(&busy.tree, None);
            }
        }),
        emergency_db: None,
    });
}

/// Frees the tree that [`landing_tree_busy_for`] holds.
pub(super) fn free_landing_tree(world: &World) {
    let held = world.trees.held.lock().unwrap().remove(0).1;
    world.trees.landing.lock().unwrap().push(held);
}

#[test]
fn a_replay_waits_for_a_busy_landing_tree_instead_of_refusing_the_landing() {
    let mut world = overlapping_replay("unit:a");
    landing_tree_busy_for(&mut world, Some(60.0));
    let started = world.clock.now();

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("unit:a passed"), "{}", reply.text);
    assert_eq!(world.git.pushes().len(), 1);
    assert!(world.clock.now().seconds_since(started) >= 60.0);
}

#[test]
fn a_landing_tree_that_never_frees_ends_the_wait_with_an_incomplete_recheck() {
    let mut world = overlapping_replay("unit:a");
    landing_tree_busy_for(&mut world, None);
    let tip = world.git.tip_now();
    let started = world.clock.now();

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert_eq!(
        reply.json.as_ref().unwrap()["failures"][0]["outcome"],
        "incomplete"
    );
    assert!(
        reply.text.contains("after waiting 30 minutes"),
        "{}",
        reply.text
    );
    assert!(
        reply.text.contains("landing-1: someone-else"),
        "timeout should name the blocking holder: {}",
        reply.text
    );
    assert!(
        reply.text.contains("1800s"),
        "timeout should include elapsed wait seconds: {}",
        reply.text
    );
    assert!(world.clock.now().seconds_since(started) >= 30.0 * 60.0);
    assert_eq!(world.git.tip_now(), tip);
    assert!(world.git.pushes().is_empty());
    // Waiter is cleared on timeout so background verification can lease a freed tree.
    assert!(world.trees.landing_waiters.lock().unwrap().is_empty());

    // The next landing starts at the recheck: the gate it passed is not run again.
    let gates = world.gate.passes.lock().unwrap().len();
    free_landing_tree(&world);
    queue_merged_file(&world);
    let retried = world.land_as("tree-01", "local_a");
    assert_eq!(retried.exit, Exit::Success, "{}", retried.text);
    assert_eq!(world.gate.passes.lock().unwrap().len(), gates);
    assert!(
        retried.text.contains("passed for this tree"),
        "{}",
        retried.text
    );
}

#[test]
fn a_queued_replay_obtains_a_released_tree_despite_repeated_background_requests() {
    let mut world = overlapping_replay("unit:a");
    world.add_landing_tree("landing-2");
    let tip = world.git.tip_now();
    let held_a = world
        .trees
        .lease_landing("tip-family-a", &tip)
        .unwrap()
        .unwrap();
    let held_b = world
        .trees
        .lease_landing("tip-family-b", &tip)
        .unwrap()
        .unwrap();

    let trees = world.trees.clone();
    let clock = world.clock.clone();
    let waited = std::sync::Mutex::new(0.0);
    let released = std::sync::atomic::AtomicBool::new(false);
    let bg_attempts = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let bg_denied = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let bg_attempts_in = bg_attempts.clone();
    let bg_denied_in = bg_denied.clone();
    let held_b_tree = held_b.tree.clone();
    let tip_in = tip.clone();
    world.landing = std::sync::Arc::new(crate::land::Landing {
        trees: world.trees.clone(),
        gate: world.gate.clone(),
        records: world.landing.records.clone(),
        express: None,
        format: None,
        pause: std::sync::Arc::new(move |seconds| {
            // Simulate tip verification polling every 5 s (including with keep_free = 0)
            // while the replay sleeps 15 s between polls.
            let mut remaining = seconds;
            while remaining > 0.0 {
                let step = remaining.min(5.0);
                clock.advance(step);
                remaining -= step;
                let mut total = waited.lock().unwrap();
                *total += step;
                if *total >= 20.0 && !released.swap(true, Ordering::SeqCst) {
                    trees.release_landing(&held_b_tree, Some(&tip_in)).unwrap();
                }
                bg_attempts_in.fetch_add(1, Ordering::SeqCst);
                if trees
                    .lease_landing_keeping("tip-background", &tip_in, 0)
                    .unwrap()
                    .is_none()
                {
                    bg_denied_in.fetch_add(1, Ordering::SeqCst);
                }
            }
        }),
        emergency_db: None,
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("unit:a passed"), "{}", reply.text);
    assert_eq!(world.gate.judged.lock().unwrap().len(), 1);
    assert_eq!(world.git.pushes().len(), 1);
    assert!(bg_attempts.load(Ordering::SeqCst) >= 6);
    assert_eq!(
        bg_denied.load(Ordering::SeqCst),
        bg_attempts.load(Ordering::SeqCst),
        "background requests must not steal the released tree from the queued replay"
    );
    // The replay relinquished its tree and cleared its wait, so background work can proceed.
    assert!(world.trees.landing_waiters.lock().unwrap().is_empty());
    let after = world
        .trees
        .lease_landing_keeping("tip-background", &tip, 0)
        .unwrap()
        .expect("background work gets the tree once the replay finishes");
    assert_eq!(after.tree, held_b.tree);
    drop(held_a);
}

#[test]
fn a_stopped_replay_clears_its_wait_and_does_not_block_background_work() {
    let mut world = overlapping_replay("unit:a");
    let tip = world.git.tip_now();
    let busy = world
        .trees
        .lease_landing("someone-else", &tip)
        .unwrap()
        .unwrap();
    let steps = crate::steps::Steps::new(world.clock.clone());
    let activity = steps.begin(
        crate::steps::Kind::Verb("land".to_owned()),
        crate::steps::Work::default(),
    );
    let activity_in = activity.clone();
    let clock = world.clock.clone();
    world.landing = std::sync::Arc::new(crate::land::Landing {
        trees: world.trees.clone(),
        gate: world.gate.clone(),
        records: world.landing.records.clone(),
        express: None,
        format: None,
        pause: std::sync::Arc::new(move |seconds| {
            clock.advance(seconds);
            activity_in.request_stop().unwrap();
        }),
        emergency_db: None,
    });

    let reply = {
        let _entered = activity.enter();
        world.land_as("tree-01", "local_a")
    };

    assert_ne!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        world.trees.landing_waiters.lock().unwrap().is_empty(),
        "stopped replay must withdraw its waiter"
    );
    world.trees.release_landing(&busy.tree, None).unwrap();
    assert!(
        world
            .trees
            .lease_landing("tip-background", &tip)
            .unwrap()
            .is_some(),
        "background verification proceeds after replay stops"
    );
}

/// A world whose gate fails on a check that fails at the tip too, while the only landing tree is
/// held for another holder.
fn comparison_without_a_free_tree(free_after: Option<f64>) -> World {
    let mut world = broken_b();
    world.git.land_other(&[("b.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    landing_tree_busy_for(&mut world, free_after);
    world
}

#[test]
fn a_failing_gate_waits_for_a_landing_tree_to_compare_the_check_with_staging() {
    let world = comparison_without_a_free_tree(Some(60.0));
    let started = world.clock.now();

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply
            .text
            .contains("fail without this change too: unit:both"),
        "{}",
        reply.text
    );
    assert_eq!(world.git.pushes().len(), 1);
    assert!(world.clock.now().seconds_since(started) >= 60.0);
}

#[test]
fn a_gate_comparison_gives_up_on_a_landing_tree_after_30_minutes() {
    let world = comparison_without_a_free_tree(None);
    let started = world.clock.now();

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    for part in ["after waiting 30 minutes", "landing-1: someone-else"] {
        assert!(reply.text.contains(part), "{}", reply.text);
    }
    assert!(world.clock.now().seconds_since(started) >= 30.0 * 60.0);
    assert!(world.git.pushes().is_empty());
    assert!(world.trees.landing_waiters.lock().unwrap().is_empty());
}

/// Two landings that each hold a tree and wait for another would wait for each other.
#[test]
fn a_landing_that_holds_a_landing_tree_does_not_wait_for_another() {
    let world = comparison_without_a_free_tree(None);
    let tip = world.git.tip_now();
    let tree = GateTree {
        tree: "landing-2".parse().unwrap(),
        path: "/ignite-test-trees/landing-2".into(),
    };
    let rebased = Rebased {
        onto: tip.clone(),
        head: tip.clone(),
        landed_since: 0,
    };
    let options = RunOptions {
        verb: "land".into(),
        class: Class::Land,
        stage: RunStage::Gate,
        rerun: false,
        ticket: None,
        session: None,
        reserve: None,
    };
    let gate_history = std::sync::Arc::new(crate::checks::GateHistory::default());
    let pass = Pass {
        repair: None,
        holder: "mine",
        tree: &tree,
        borrowable: true,
        rebased: &rebased,
        options: &options,
        carried: None,
        earlier: None,
        onto_tip: true,
        replays: true,
        own: &std::collections::BTreeSet::new(),
        turns: None,
        set_aside: None,
        doubted: &Doubted::default(),
        history: &gate_history,
    };
    let checks = ["unit:both".parse().unwrap()];
    let started = world.clock.now();

    let compared = world.landing.at_base(&world.ctx, &pass, &tip, &checks);

    assert!(compared.is_err());
    assert!(world.clock.now().seconds_since(started) < 1.0);
    assert!(world.trees.landing_waiters.lock().unwrap().is_empty());
}

/// On December 26, 2026 the second pass of a landing took 1,721 seconds, and the records explained
/// half a minute of it. Here `staging` moves while a replay waits for a tree, so its pass ends
/// with nothing run. Resetting the tree takes 40 seconds and a wait inside that 20 more. Each is
/// recorded once with its own times, in the lost pass as in the one that lands, and the checks
/// that ran are charged to neither. The tree is never checked out at the replay that was lost.
#[test]
fn a_lost_pass_records_its_slow_step_and_nested_wait_once_and_skips_the_lost_replay() {
    use ignite_core::fakes::FakeHub;
    use ignite_core::ids::Commit;
    use ignite_core::time::Timestamp;
    use std::sync::{Arc, Mutex};

    let mut world = overlapping_replay("unit:a");
    queue_merged_file(&world);
    let busy = world.trees.landing.lock().unwrap().pop();
    let (trees, git, clock) = (world.trees.clone(), world.git.clone(), world.clock.clone());
    let busy = Mutex::new(busy);
    Arc::get_mut(&mut world.landing).unwrap().pause = Arc::new(move |seconds| {
        clock.advance(seconds);
        if let Some(tree) = busy.lock().unwrap().take() {
            git.land_other(&[("b.txt", "landed meanwhile")]);
            trees.landing.lock().unwrap().push(tree);
        }
    });
    let checkouts: Arc<Mutex<Vec<Commit>>> = Arc::default();
    let (seen, clock) = (checkouts.clone(), world.clock.clone());
    *world.trees.on_replay_checkout.lock().unwrap() = Some(Box::new(move |at| {
        seen.lock().unwrap().push(at.clone());
        clock.advance(25.0);
        {
            let _copy = crate::steps::waiting("a build directory copy");
            clock.advance(20.0);
        }
        clock.advance(15.0);
    }));
    let clock = world.clock.clone();
    world.gate.during_recheck(move || clock.advance(100.0));
    let began = world.clock.now();
    let steps = crate::steps::Steps::new(world.clock.clone());
    let activity = steps.begin(
        crate::steps::Kind::Verb("land".to_owned()),
        crate::steps::Work::default(),
    );

    let reply = {
        let _entered = activity.enter();
        world.land_as("tree-01", "local_a")
    };

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(reply.json.as_ref().unwrap()["passes"], 2);
    let pushed = world.git.pushes()[0].1.clone();
    let new_tip = world.git.parent_of(&pushed).unwrap();
    assert_eq!(*checkouts.lock().unwrap(), [new_tip, pushed]);
    assert!(
        reply
            .text
            .contains("steps    outside checks and waits: 80 s checking replay"),
        "{}",
        reply.text
    );

    let hub = Arc::new(FakeHub::default());
    let cache = crate::cache::ResultCache::new(
        ignite_store::local::open_in_memory().unwrap(),
        hub.clone(),
        "m-1".parse().unwrap(),
        world.clock.clone(),
    );
    cache.record_waits_and_disk(&activity.test_snapshot(), "version");
    let since = |at: Timestamp| at.seconds_since(began);
    let records = hub.stored_records();
    let mut spans: Vec<_> = records
        .iter()
        .map(|r| {
            (
                r.family.as_deref().unwrap(),
                since(r.at) - r.wall_s,
                since(r.at),
            )
        })
        .collect();
    spans.sort_by(|a, b| a.1.total_cmp(&b.1));
    assert_eq!(
        spans,
        [
            // The lost pass: the wait for a tree, the reset, and the copy inside it.
            ("land:landing-tree", 0.0, 15.0),
            ("land:step", 15.0, 40.0),
            ("land:tree-copy", 40.0, 60.0),
            // The pass that lands begins at 75 seconds with a step of the same name, because every
            // commit here has one short name. Its checks run for 100 seconds after the last step.
            ("land:step", 60.0, 100.0),
            ("land:tree-copy", 100.0, 120.0),
            ("land:step", 120.0, 135.0),
        ]
    );
}
