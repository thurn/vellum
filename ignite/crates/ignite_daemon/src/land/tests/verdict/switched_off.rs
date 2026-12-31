//! A ticket that holds a switched-off check lands by verdict: its gate runs once, on the ticket's
//! own base, and only the held check runs again on the replayed commit, which alone switches it
//! on.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ignite_core::ids::Commit;
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::{OpenRegression, ResultKey};
use ignite_core::traits::Clock;

use super::super::express::{FakeExpress, express_world};
use super::super::fakes::key;
use super::super::watch::in_activity;
use super::turn::{LONG_S, SHORT_S, other_lands, others_land_during_first_rechecks};
use super::{TREE, World, in_verdict_mode, world, world_with_checks};
use crate::steps;

const LANDING_TREE: &str = "/ignite-test-trees/landing-1";

/// Has `t.1` hold `check`, which is switched off.
fn switch_off(world: &World, check: &str) {
    hold_off(world, &[check]);
}

/// Has `t.1` hold `checks`, which are switched off.
fn hold_off(world: &World, checks: &[&str]) {
    let held = checks.iter().map(|check| OpenRegression {
        check: check.parse().unwrap(),
        ticket: "t.1".parse().unwrap(),
        off: true,
        retiring: false,
    });
    world.hub.hub.set_open_regressions(held.collect());
}

/// Has `hook` happen while the next recheck without one lists its first checks.
fn on_listing(world: &World, hook: impl FnOnce() + Send + 'static) {
    let mut hooks = world.gate.on_replay_listing.lock().unwrap();
    hooks.push_back(Box::new(hook));
}

/// `t.1` fixes `a.txt` and holds `unit:both`, which reads `b.txt` as well. While its gate runs,
/// another landing writes `text` to `path`.
pub(super) fn moved_during_the_gate(path: &'static str, text: &'static str) -> World {
    let world = in_verdict_mode(world());
    switch_off(&world, "unit:both");
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "fixed")]);
    let git = world.git.clone();
    world.queue_hook(move || git.land_other(&[(path, text)]));
    world
}

/// The key of `unit:both` on the last replayed commit, which the landing tree still holds.
fn key_on_replay(world: &World) -> ResultKey {
    let tree = Path::new(LANDING_TREE);
    key(&world.ctx, tree, "unit:both", &["a.txt", "b.txt"])
}

/// The trees in which a gate or a run of held checks took place, in order.
fn judged_in(world: &World) -> Vec<PathBuf> {
    let judged = world.gate.judged.lock().unwrap();
    judged.iter().map(|(path, _)| path.clone()).collect()
}

/// On 2026-12-24 two finished changes lost 12 passes, 331 minutes, because their whole gate had to
/// run on a `staging` commit that then stood still.
#[test]
fn a_held_check_runs_on_the_replay_and_is_switched_on_without_a_second_gate() {
    let world = moved_during_the_gate("b.txt", "theirs");
    let base = world.git.tip_now();

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    // One gate in the ticket tree, then only the held check, in a landing tree.
    assert_eq!(judged_in(&world), [TREE, LANDING_TREE].map(PathBuf::from));
    let passes = world.gate.passes.lock().unwrap().clone();
    assert_eq!(passes.len(), 2, "{passes:?}");
    assert!(passes[0].contains(&"unit:both".to_owned()), "{passes:?}");
    assert_eq!(passes[1], ["unit:both"]);
    assert!(
        reply.text.contains("recheck  unit:both passed on"),
        "{}",
        reply.text
    );
    let landings = world.landings();
    assert_eq!(landings.len(), 1);
    assert_eq!(landings[0].switch_on, ["unit:both".parse().unwrap()]);
    assert_eq!(landings[0].work.gated_base, Some(base));
    // The hub gets the key of the pushed inputs, which is not the gate's.
    let proven = key_on_replay(&world);
    let checked_out: Commit =
        world.git.repo.lock().unwrap().checked_out[Path::new(LANDING_TREE)].clone();
    assert_eq!(checked_out, world.git.pushes()[0].1);
    assert_eq!(
        landings[0].work.replay_passes,
        std::slice::from_ref(&proven)
    );
    assert!(!landings[0].work.repair_passes.contains(&proven));
}

#[test]
fn a_held_check_that_fails_on_the_replay_refuses_the_landing_and_stays_off() {
    for incomplete in [false, true] {
        let world = moved_during_the_gate("b.txt", "theirs");
        let rule = ("unit:both", "b.txt", "theirs");
        let rules = if incomplete {
            &world.gate.incomplete_by
        } else {
            &world.gate.broken_by
        };
        rules.lock().unwrap().push(rule);

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
        let failure = &reply.json.as_ref().unwrap()["failures"][0];
        assert_eq!(failure["check"], "unit:both");
        let outcome = if incomplete { "incomplete" } else { "fail" };
        assert_eq!(failure["outcome"], outcome, "{}", reply.text);
        assert!(world.git.pushes().is_empty());
        assert!(world.landings().is_empty());
        assert!(world.hub.hub.regressions().is_empty());
        assert_eq!(world.hub.holder("staging"), None);
        assert_eq!(world.trees.landing.lock().unwrap().len(), 1);
    }
}

#[test]
fn a_held_check_whose_inputs_the_replay_kept_is_answered_from_the_cache() {
    let world = moved_during_the_gate("c.txt", "theirs");

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let passes = world.gate.passes.lock().unwrap().clone();
    assert_eq!(passes.len(), 2, "{passes:?}");
    assert!(passes[1].is_empty(), "{passes:?}");
    let landings = world.landings();
    assert_eq!(landings[0].switch_on, ["unit:both".parse().unwrap()]);
    assert_eq!(landings[0].work.replay_passes, [key_on_replay(&world)]);
}

/// Of the two landings that each win the race for a push, only the first touches an input.
#[test]
fn when_the_tip_moves_again_only_a_held_check_whose_inputs_moved_runs_again() {
    let world = moved_during_the_gate("c.txt", "one");
    let mut before = world.git.landed_before_push.lock().unwrap();
    before.push_back(vec![("b.txt", "two")]);
    before.push_back(vec![("c.txt", "three")]);
    drop(before);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let passes = world.gate.passes.lock().unwrap().clone();
    // The second pass on the replay answers the last push too, so its family is not listed again.
    let on_replays = [vec![], vec!["unit:both".to_owned()]];
    assert_eq!(passes[1..], on_replays);
    assert_eq!(
        world.landings()[0].work.replay_passes,
        [key_on_replay(&world)]
    );
}

/// The landing loses its push to each commit of `landed` in turn. Returns the runs of the held
/// check's family on a replay, each with the checks that the result cache did not answer.
fn held_runs_while_the_tip_moves(world: &World, landed: &[(&'static str, &'static str)]) -> usize {
    let mut before = world.git.landed_before_push.lock().unwrap();
    before.extend(landed.iter().map(|edit| vec![*edit]));
    drop(before);
    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(reply.json.unwrap()["passes"], 1 + landed.len());
    // The hub still gets the pass, under the key that the pushed commit gives it.
    let landings = world.landings();
    assert_eq!(landings[0].switch_on, ["unit:both".parse().unwrap()]);
    let proven = &landings[0].work.replay_passes;
    let pushed = world.git.pushes()[0].1.clone();
    let tree = Path::new(LANDING_TREE);
    world.git.check_out(tree, &pushed);
    assert_eq!(*proven, [key_on_replay(world)]);
    judged_in(world).len() - 1
}

/// Each pass used to run the family of a held check again, which lists it and so builds its
/// programs at the new commit, although the commits since had changed nothing the check reads.
/// Three lost pushes made four runs.
#[test]
fn a_held_check_that_passed_on_a_replay_runs_again_only_when_its_key_may_have_changed() {
    let unread = ("c.txt", "unread");
    for (landed, runs) in [
        (vec![unread, ("c.txt", "two"), ("c.txt", "three")], 1),
        (vec![unread, ("b.txt", "read"), ("c.txt", "two")], 2),
        // The check does not read this file, but its command or its digest depends on it.
        (vec![unread, ("d.txt", "settings"), ("c.txt", "two")], 2),
    ] {
        let world = moved_during_the_gate("b.txt", "theirs");
        let mut rules = world.gate.rekeyed_by.lock().unwrap();
        rules.push(("unit:both", "d.txt"));
        drop(rules);

        assert_eq!(
            held_runs_while_the_tip_moves(&world, &landed),
            runs,
            "{landed:?}"
        );
    }
}

/// A pass from an earlier replay never hides a failure that a later commit brings.
#[test]
fn a_held_check_that_a_later_commit_breaks_is_run_again_and_refuses_the_landing() {
    let world = moved_during_the_gate("b.txt", "theirs");
    let rule = ("unit:both", "b.txt", "broken");
    world.gate.broken_by.lock().unwrap().push(rule);
    let mut before = world.git.landed_before_push.lock().unwrap();
    before.extend([vec![("c.txt", "unread")], vec![("b.txt", "broken")]]);
    drop(before);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    let failure = &reply.json.as_ref().unwrap()["failures"][0];
    assert_eq!(failure["check"], "unit:both");
    assert_eq!(failure["outcome"], "fail");
    assert_eq!(judged_in(&world).len() - 1, 2);
    assert!(world.git.pushes().is_empty());
    assert!(world.landings().is_empty());
}

/// The checks run under the lease only when they fit in a turn, as every recheck does.
#[test]
fn held_checks_take_a_turn_only_when_they_fit_in_one() {
    for (seconds, lands_under_lease) in [(SHORT_S, true), (LONG_S, false)] {
        let world = moved_during_the_gate("b.txt", "theirs");
        let git = world.git.clone();
        world.gate.hooks.lock().unwrap().clear();
        world.queue_hook(move || git.land_other(&[("b.txt", "theirs")]));
        let tries = others_land_during_first_rechecks(&world, 2, seconds);

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert_eq!(*tries.lock().unwrap(), [true, !lands_under_lease]);
        let said = world.hub.acquired.lock().unwrap().clone();
        let turn = said
            .iter()
            .any(|ask| ask["ticket"] == "t.1" && ask["turn"] == true);
        assert_eq!(turn, lands_under_lease, "{said:?}");
    }
}

/// `t.1` holds `unit:both` and `unit:c`. While the first recheck lists them, which builds their
/// program, and again while they run, other landings write `c.txt`, and the recheck outlasts a
/// turn. It used to end at its listing, and the next pass built and ran both checks again.
#[test]
fn a_held_check_is_built_and_run_once_while_staging_moves_and_only_the_changed_one_runs_again() {
    let world = moved_during_the_gate("b.txt", "theirs");
    hold_off(&world, &["unit:both", "unit:c"]);
    world.gate.hooks.lock().unwrap().clear();
    let git = world.git.clone();
    world.queue_hook(move || git.land_other(&[("b.txt", "theirs"), ("c.txt", "zero")]));
    let (git, clock) = (world.git.clone(), world.clock.clone());
    on_listing(&world, move || {
        git.land_other(&[("c.txt", "one")]);
        clock.advance(LONG_S);
    });
    let (git, count) = (world.git.clone(), AtomicU32::new(0));
    world.gate.during_recheck(move || {
        if count.fetch_add(1, Ordering::SeqCst) == 0 {
            git.land_other(&[("c.txt", "two")]);
            git.land_other(&[("c.txt", "three")]);
        }
    });

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let passes = world.gate.passes.lock().unwrap().clone();
    assert_eq!(passes[1..], [vec!["unit:both", "unit:c"], vec!["unit:c"]]);
    // Each listing builds: one for both checks, and one for the check that changed.
    assert_eq!(judged_in(&world).len() - 1, 2);
    // The second pass ran in the tree of the first, which holds the builds.
    assert_eq!(world.trees.leased.lock().unwrap().len(), 1);
    // The hub gets the passes under the keys of the pushed files.
    let pushed = world.git.pushes()[0].1.clone();
    let tree = Path::new(LANDING_TREE);
    world.git.check_out(tree, &pushed);
    let mut proven = world.landings()[0].work.replay_passes.clone();
    proven.sort_by(|a, b| a.check.cmp(&b.check));
    let on_c = key(&world.ctx, tree, "unit:c", &["c.txt"]);
    assert_eq!(proven, [key_on_replay(&world), on_c]);
}

/// Each time the check's program is built, another landing changes what the check reads. The
/// first build takes too long for a turn, and the second does not. The landing takes its turn by
/// the second, and nobody can move the tip during it.
#[test]
fn a_held_check_takes_its_turn_by_the_time_of_its_last_build() {
    let world = moved_during_the_gate("b.txt", "theirs");
    let tries = Arc::new(Mutex::new(Vec::new()));
    for (n, seconds) in [(1, LONG_S), (2, 200.0), (3, 200.0)] {
        let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
        let slot = tries.clone();
        on_listing(&world, move || {
            let won = other_lands(&hub, &git, n);
            slot.lock().unwrap().push(won);
            if won {
                clock.advance(seconds);
            }
        });
    }

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*tries.lock().unwrap(), [true, true, false]);
    assert_eq!(world.hub.turns_taken(), 1);
    assert_eq!(judged_in(&world).len() - 1, 3);
    assert_eq!(
        world.landings()[0].work.replay_passes,
        [key_on_replay(&world)]
    );
}

/// The other checks of a turn outlast it, after the held check has passed in it. The turn ends at
/// its limit and pushes nothing. The next pass does not run the held check again.
#[test]
fn a_held_check_that_passed_in_a_turn_that_was_cut_off_does_not_run_again() {
    let mut world = moved_during_the_gate("b.txt", "theirs");
    world.ctx.config.land.recheck_builds = true;
    world.gate.builds.lock().unwrap().push("unit");
    switch_off(&world, "unit:c");
    world.gate.hooks.lock().unwrap().clear();
    let both = |n: &str| [("b.txt", n.to_owned()), ("c.txt", n.to_owned())];
    let land = move |git: &super::super::fakes::TestGit, n: &str| {
        let edits = both(n);
        git.land_other(&edits.each_ref().map(|(path, text)| (*path, text.as_str())));
    };
    let git = world.git.clone();
    world.queue_hook(move || land(&git, "one"));
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let (began, count) = (Mutex::new(None), AtomicU32::new(0));
    // Each recheck runs the held check, then the checks of the build family.
    world
        .gate
        .during_recheck(move || match count.fetch_add(1, Ordering::SeqCst) + 1 {
            2 => {
                assert!(hub.other_takes("staging", || land(&git, "two")));
                clock.advance(60.0);
            }
            3 => {
                assert_eq!(hub.holder("staging").as_deref(), Some("m-1:t.1"));
                *began.lock().unwrap() = Some(clock.now());
            }
            4 => {
                clock.advance(SHORT_S);
                let activity = steps::current().expect("the landing's activity");
                assert!(activity.wait_stop_requested(Duration::from_secs(120)));
                let began = began.lock().unwrap().expect("the turn");
                assert!(clock.now().seconds_since(began) <= SHORT_S);
            }
            _ => {}
        });

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let ended = "turn ended after 4 minutes";
    assert!(reply.text.contains(ended), "{}", reply.text);
    let passes = world.gate.passes.lock().unwrap().clone();
    assert_eq!(passes[1..], [["unit:c"], ["unit:c"]]);
    assert_eq!(world.git.pushes().len(), 1);
}

/// Strict mode, a change to Ignite's own source and one the express lane takes gate the change on
/// the exact commit that lands.
#[test]
fn strict_ignite_and_express_landings_gate_held_checks_on_the_tip() {
    const SOURCE: &str = "ignite/crates/ignite_core/src/x.rs";
    let lane = Arc::new(FakeExpress::default());
    let strict = world();
    let ignite = in_verdict_mode(world_with_checks(vec![("unit:a", vec![SOURCE])]));
    let express = in_verdict_mode(express_world(&lane));
    for (world, file, check) in [
        (strict, "a.txt", "unit:a"),
        (ignite, SOURCE, "unit:a"),
        (express, "ignite/lib.rs", "rel:smoke"),
    ] {
        switch_off(&world, check);
        world.hold("tree-01", "t.1", "local_a", &[(file, "fixed")]);
        world.git.land_other(&[("c.txt", "before")]);
        let tip = world.git.tip_now();

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{file}: {}", reply.text);
        assert_eq!(super::base_of(&world), tip, "{file}");
        let landings = world.landings();
        assert_eq!(landings[0].work.gated_base, None, "{file}");
        assert_eq!(landings[0].switch_on, [check.parse().unwrap()], "{file}");
        assert_eq!(landings[0].work.repair_passes.len(), 1, "{file}");
    }
    assert!(lane.ran.lock().unwrap().is_empty());
}
