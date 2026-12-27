//! A ticket that holds a switched-off check lands by verdict: its gate runs once, on the ticket's
//! own base, and only the held check runs again on the replayed commit, which alone switches it
//! on.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ignite_core::ids::Commit;
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::{OpenRegression, ResultKey};

use super::super::express::{FakeExpress, express_world};
use super::super::fakes::key;
use super::turn::{LONG_S, SHORT_S, others_land_during_first_rechecks};
use super::{TREE, World, in_verdict_mode, world, world_with_checks};

const LANDING_TREE: &str = "/ignite-test-trees/landing-1";

/// Has `t.1` hold `check`, which is switched off.
fn switch_off(world: &World, check: &str) {
    world.hub.hub.set_open_regressions(vec![OpenRegression {
        check: check.parse().unwrap(),
        ticket: "t.1".parse().unwrap(),
        off: true,
        retiring: false,
    }]);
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
    let on_replays = [vec![], vec!["unit:both".to_owned()], vec![]];
    assert_eq!(passes[1..], on_replays);
    assert_eq!(
        world.landings()[0].work.replay_passes,
        [key_on_replay(&world)]
    );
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
