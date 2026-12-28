//! Landings that lose the race for the tip: the next pass gates in the same tree, and judges
//! again only the families whose inputs the commits landed since touch.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ignite_core::ids::{Commit, TreeId};
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::ProtectionStep;
use ignite_core::time::Timestamp;

use super::fakes::LeaseHub;
use super::protection::{ask, blocked, head, in_each_pause};
use super::verdict::turn::{SHORT_S, other_lands};
use super::watch::in_activity;
use super::{World, world_with_checks};
use crate::land::env::GateTree;
use crate::steps;

/// A world with two check families, `fa` reading `a.txt` and `fb` reading `b.txt`, and a ticket
/// in `tree-01` that edits `a.txt`.
fn two_families() -> Arc<World> {
    let world = world_with_checks(vec![("fa:a", vec!["a.txt"]), ("fb:b", vec!["b.txt"])]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    Arc::new(world)
}

/// While the landing's first gate runs, another machine lands `changes`.
fn lands_during_first_gate(world: &Arc<World>, changes: &'static [(&'static str, &'static str)]) {
    let other = world.clone();
    world.queue_hook(move || other.git.land_other(changes));
}

pub(super) fn judged(world: &World) -> Vec<(PathBuf, Vec<String>)> {
    world.gate.judged.lock().unwrap().clone()
}

#[test]
fn a_lost_race_whose_landed_commits_touch_no_gated_input_pushes_without_a_second_gate() {
    let world = two_families();
    lands_during_first_gate(&world, &[("z.txt", "unread")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    assert!(reply.text.contains("carried  2 families"), "{}", reply.text);
    assert_eq!(judged(&world).len(), 1, "{:?}", judged(&world));
    let pushes = world.git.pushes();
    assert_eq!(pushes.len(), 1);
    // The pushed commit is the rebase onto the commit that landed during the first gate.
    let history = world.git.repo.lock().unwrap().history.clone();
    assert_eq!(history.len(), 3);
    assert_eq!(history[2], pushes[0].1);
    assert_eq!(world.git.parent_of(&pushes[0].1), Some(history[1].clone()));
}

#[test]
fn a_lost_race_judges_again_only_the_families_the_landed_commits_touch() {
    let world = two_families();
    lands_during_first_gate(&world, &[("b.txt", "theirs")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    let judged = judged(&world);
    assert_eq!(judged.len(), 2, "{judged:?}");
    assert_eq!(judged[0].1, ["fa", "fb"]);
    assert_eq!(judged[1].1, ["fb"]);
    assert_eq!(world.gate.passes.lock().unwrap()[1], ["fb:b"]);
    // The carried family's verdict is still part of the landing's gate.
    assert!(
        reply.text.contains("2 checks: 1 from cache, 1 run"),
        "{}",
        reply.text
    );
    assert!(reply.text.contains("carried  1 family"), "{}", reply.text);
}

#[test]
fn a_landing_keeps_its_landing_tree_across_passes() {
    let world = two_families();
    world.trees.landing.lock().unwrap().push(GateTree {
        tree: TreeId::new("landing-2").unwrap(),
        path: PathBuf::from("/ignite-test-trees/landing-2"),
    });
    // Something landed before the landing started, so its first pass takes a landing tree.
    world.git.land_other(&[("c.txt", "before")]);
    lands_during_first_gate(&world, &[("b.txt", "theirs")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    let leased = world.trees.leased.lock().unwrap().clone();
    assert_eq!(leased.len(), 1, "{leased:?}");
    let path = PathBuf::from(format!("/ignite-test-trees/{}", leased[0]));
    let judged = judged(&world);
    assert_eq!(judged.len(), 2, "{judged:?}");
    assert!(judged.iter().all(|(tree, _)| *tree == path), "{judged:?}");
    assert_eq!(world.git.pushes()[0].0, path);
    assert!(world.trees.held.lock().unwrap().is_empty());
    assert_eq!(world.trees.landing.lock().unwrap().len(), 2);
}

#[test]
fn a_rebased_landing_gates_in_its_ticket_tree_when_that_builds_less() {
    let world = two_families();
    world.trees.landing.lock().unwrap().push(GateTree {
        tree: TreeId::new("landing-2").unwrap(),
        path: PathBuf::from("/ignite-test-trees/landing-2"),
    });
    world
        .trees
        .ticket_builds_less
        .store(true, std::sync::atomic::Ordering::SeqCst);
    // Something landed before the landing started, which alone would take a landing tree.
    world.git.land_other(&[("c.txt", "before")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(world.trees.leased.lock().unwrap().is_empty());
    let ticket = PathBuf::from("/ignite-test-trees/tree-01");
    let judged = judged(&world);
    assert!(judged.iter().all(|(tree, _)| *tree == ticket), "{judged:?}");
}

#[test]
fn a_landing_that_started_in_its_ticket_tree_stays_there_after_a_lost_race() {
    let world = two_families();
    lands_during_first_gate(&world, &[("b.txt", "theirs")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(world.trees.leased.lock().unwrap().is_empty());
    let ticket = PathBuf::from("/ignite-test-trees/tree-01");
    let judged = judged(&world);
    assert_eq!(judged.len(), 2, "{judged:?}");
    assert!(judged.iter().all(|(tree, _)| *tree == ticket), "{judged:?}");
}

#[test]
fn a_failed_gate_after_a_lost_race_frees_the_kept_landing_tree() {
    let world = two_families();
    world.git.land_other(&[("c.txt", "before")]);
    let other = world.clone();
    world.queue_hook(move || {
        other.git.land_other(&[("b.txt", "theirs")]);
        other.gate.failing.lock().unwrap().insert("fb:b".to_owned());
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(world.trees.held.lock().unwrap().is_empty());
    assert_eq!(world.trees.landing.lock().unwrap().len(), 1);
    assert!(world.git.pushes().is_empty());
}

/// A verdict-mode landing whose base is older than the limit rebases its ticket tree and gates
/// there. Before the gate, the tree is offered a warmer build: its own is taken to match the
/// commit the session had checked out, and donors are measured against the rebased commit.
#[test]
fn a_rebased_verdict_landing_offers_its_tree_a_warmer_build_before_the_gate() {
    let mut world = world_with_checks(vec![("fa:a", vec!["a.txt"])]);
    world.ctx.config.land.mode = ignite_core::config::LandMode::Verdict;
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    let tree = PathBuf::from("/ignite-test-trees/tree-01");
    let before = world.git.repo.lock().unwrap().checked_out[&tree].clone();
    world.clock.advance(13.0 * 3600.0);
    world.git.land_other(&[("c.txt", "later")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let rebased = world.git.repo.lock().unwrap().checked_out[&tree].clone();
    assert_ne!(rebased, before);
    assert_eq!(
        *world.trees.seeds.lock().unwrap(),
        [(TreeId::new("tree-01").unwrap(), before, rebased)]
    );
}

/// A file of Ignite's own source, which a verdict-mode landing gates on the exact tip.
pub(super) const CORE: &str = "ignite/crates/ignite_core/src/a.rs";

/// A verdict-mode world whose release family `rel` reads Ignite's source, and whose family `fs`
/// reads that source and `engine/e.rs`, as a check manifest's family reads both the manifest and
/// the code it checks. The ticket in `tree-01` edits Ignite's source.
fn ignite_change_in_verdict_mode() -> Arc<World> {
    let mut world = super::release::release_world(
        vec![
            (
                "rel:smoke",
                vec![CORE, "ignite/crates/ignite_core/src/b.rs"],
            ),
            ("fs:all", vec![CORE, "engine/e.rs"]),
        ],
        Vec::new(),
        Vec::new(),
    );
    world.ctx.config.land.mode = ignite_core::config::LandMode::Verdict;
    world.hold("tree-01", "t.1", "local_a", &[(CORE, "mine")]);
    Arc::new(world)
}

/// A commit that lands during the gate of an Ignite change and touches only what a family other
/// than Ignite's own reads sends nothing back to be judged: the next pass pushes at once. Each
/// pass of such a landing in a cloud container once rebuilt the client and replayed every card
/// moment because engine commits kept landing.
#[test]
fn an_ignite_change_in_verdict_mode_judges_nothing_again_after_an_unrelated_tip_move() {
    let world = ignite_change_in_verdict_mode();
    lands_during_first_gate(&world, &[("engine/e.rs", "theirs")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    assert!(reply.text.contains("carried  2 families"), "{}", reply.text);
    assert_eq!(
        judged(&world),
        [(tree_path(), vec!["rel".to_owned(), "fs".to_owned()])]
    );
    assert_eq!(world.git.pushes().len(), 1);
}

/// A commit that lands during the gate of an Ignite change and touches Ignite's own source sends
/// the release family back to be judged on the exact tip, and only that family.
#[test]
fn an_ignite_change_in_verdict_mode_judges_the_release_family_again_when_ignite_moved() {
    let world = ignite_change_in_verdict_mode();
    lands_during_first_gate(
        &world,
        &[
            ("ignite/crates/ignite_core/src/b.rs", "theirs"),
            ("engine/e.rs", "theirs"),
        ],
    );

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let judged = judged(&world);
    assert_eq!(judged.len(), 2, "{judged:?}");
    assert_eq!(judged[1].1, ["rel"]);
    assert!(reply.text.contains("carried  1 family"), "{}", reply.text);
}

/// In strict mode every family whose inputs the landed commits touch is judged again.
#[test]
fn an_ignite_change_in_strict_mode_judges_again_every_family_the_tip_move_touched() {
    let world = ignite_change_in_verdict_mode();
    let mut world = Arc::try_unwrap(world).ok().unwrap();
    world.ctx.config.land.mode = ignite_core::config::LandMode::Strict;
    let world = Arc::new(world);
    lands_during_first_gate(&world, &[("engine/e.rs", "theirs")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let judged = judged(&world);
    assert_eq!(judged.len(), 2, "{judged:?}");
    assert_eq!(judged[1].1, ["fs"]);
}

/// A cloud container's landing of an Ignite change, with the fleet's settings: verdict mode,
/// `[gate] zero_extra_builds` and `[land] recheck_builds`. The release family `rel` and the
/// build family `bld` read Ignite's source, as the release family and Ignite's clippy do; `src`
/// reads every file, as the `source` family's kept listing does. The ticket edits Ignite.
fn cloud_ignite_change() -> Arc<World> {
    cloud_ignite_change_with(vec![
        ("rel:smoke", vec![CORE, IGNITE_B]),
        ("bld:core", vec![CORE, IGNITE_B]),
        ("src:all", vec![CORE, IGNITE_B, "engine/e.rs"]),
    ])
}

/// [`cloud_ignite_change`] with `checks`.
pub(super) fn cloud_ignite_change_with(
    checks: Vec<(&'static str, Vec<&'static str>)>,
) -> Arc<World> {
    let mut world = super::release::release_world(checks, Vec::new(), Vec::new());
    world.ctx.config.land.mode = ignite_core::config::LandMode::Verdict;
    world.ctx.config.land.recheck_builds = true;
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.machine = "cloud-cse_test".parse().unwrap();
    world.gate.builds.lock().unwrap().push("bld");
    world
        .hub
        .hub
        .insert_ticket(super::ticket_titled("t.1", "Change Ignite"));
    world.hold("tree-01", "t.1", "local_a", &[(CORE, "mine")]);
    Arc::new(world)
}

pub(super) const IGNITE_B: &str = "ignite/crates/ignite_core/src/b.rs";

/// The comments a cloud landing posted on its ticket.
pub(super) fn comments(world: &World) -> Vec<String> {
    use ignite_core::protocol::tickets::Operation;
    let batches = world.hub.hub.batches();
    batches
        .into_iter()
        .flat_map(|batch| batch.ops)
        .filter_map(|op| match op {
            Operation::Comment { text, .. } => Some(text),
            _ => None,
        })
        .collect()
}

/// A cloud landing of an Ignite change once gated again in full each time the tip moved, the
/// `source` family included: `[gate] zero_extra_builds` turned carrying off. A commit outside
/// every family judged again on the exact tip now sends nothing back to be judged, and one
/// under `ignite/` sends back only the release family and the build family.
#[test]
fn a_cloud_ignite_landing_judges_again_only_the_exact_tip_families_their_inputs_moved() {
    let world = cloud_ignite_change();
    lands_during_first_gate(&world, &[("engine/e.rs", "theirs")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    assert!(reply.text.contains("carried  3 families"), "{}", reply.text);
    let all = vec!["rel".to_owned(), "bld".to_owned(), "src".to_owned()];
    assert_eq!(judged(&world), [(tree_path(), all.clone())]);
    assert!(world.gate.family_runs.lock().unwrap().is_empty());
    assert_eq!(world.git.pushes().len(), 1);
    let posted = comments(&world);
    assert_eq!(posted.len(), 1, "{posted:?}");
    assert!(
        posted[0].starts_with("Landing pass 1 (gated on the exact tip) took "),
        "{posted:?}"
    );

    let world = cloud_ignite_change();
    lands_during_first_gate(&world, &[(IGNITE_B, "theirs"), ("engine/e.rs", "theirs")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let judged = judged(&world);
    assert_eq!(judged.len(), 2, "{judged:?}");
    assert_eq!(judged[0].1, all);
    assert_eq!(judged[1].1, ["rel", "bld"]);
    assert!(reply.text.contains("carried  1 family"), "{}", reply.text);
    assert_eq!(world.git.pushes().len(), 1);
}

fn tree_path() -> PathBuf {
    PathBuf::from("/ignite-test-trees/tree-01")
}

/// Who held the lease at each try of another machine to land, in order.
type Holders = Arc<Mutex<Vec<Option<String>>>>;

/// During each of the next `gates` gates, another machine tries once to land an edit of Ignite's
/// own source, so each pass that it beats sends the exact-tip families back to be judged.
/// Returns who held the lease at each try, in order.
fn others_land_during(world: &Arc<World>, gates: usize) -> Holders {
    let held = Arc::new(Mutex::new(Vec::new()));
    for n in 0..gates {
        let (other, slot) = (world.clone(), held.clone());
        world.queue_hook(move || {
            slot.lock().unwrap().push(other.hub.holder("staging"));
            other.hub.other_takes("staging", || {
                other.git.land_other(&[(IGNITE_B, &format!("other {n}"))]);
            });
        });
    }
    held
}

/// The landing's own name as a holder of the lease.
fn own() -> String {
    "cloud-cse_test:t.1".to_owned()
}

/// A cloud landing of an Ignite change lost four passes in a row to a moved tip, 42 minutes in
/// all, because only a landing by verdict took a turn.
#[test]
fn an_exact_tip_landing_that_lost_two_passes_holds_the_lease_through_its_third_and_lands() {
    let world = cloud_ignite_change();
    let held = others_land_during(&world, 3);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*held.lock().unwrap(), [None, None, Some(own())]);
    assert!(reply.text.contains("in pass 3 ("), "{}", reply.text);
    // The turn judges the families that the pass before it judged without one, and the release
    // family's checks ran on the commit that lands, so it moves the release ref.
    let judged = judged(&world);
    assert_eq!(judged.len(), 3, "{judged:?}");
    assert_eq!(judged[1].1, ["rel", "bld"]);
    assert_eq!(judged[2], judged[1]);
    let passes = world.gate.passes.lock().unwrap().clone();
    assert_eq!(passes[1], ["rel:smoke", "bld:core"]);
    assert_eq!(passes[2], passes[1]);
    assert_eq!(super::release::released(&world), ["release"]);
    let last = world.hub.acquired.lock().unwrap().last().cloned().unwrap();
    assert_eq!((&last["turn"], &last["lost"]), (&true.into(), &2.into()));
    assert_eq!(world.git.pushes().len(), 1);
    assert_eq!(world.hub.holder("staging"), None);
}

#[test]
fn an_exact_tip_turn_ends_at_its_limit_and_the_landing_goes_on_and_takes_another() {
    let world = cloud_ignite_change();
    let held = others_land_during(&world, 2);
    // The gate of the first turn does not end until the turn's limit stops it.
    let (during, slot) = (world.clone(), held.clone());
    world.queue_hook(move || {
        slot.lock().unwrap().push(during.hub.holder("staging"));
        during.clock.advance(4.0 * 60.0);
        let activity = steps::current().expect("the landing's activity");
        assert!(activity.wait_stop_requested(Duration::from_secs(120)));
    });
    let after = others_land_during(&world, 3);

    let (activity, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(!activity.stop_requested());
    assert_eq!(*held.lock().unwrap(), [None, None, Some(own())]);
    assert_eq!(*after.lock().unwrap(), [None, None, Some(own())]);
    assert_eq!(world.hub.turns_taken(), 2);
    assert_eq!(world.hub.holder("staging"), None);
    let posted = comments(&world);
    assert_eq!(posted.len(), 5, "{posted:?}");
    assert!(
        posted[2].contains("pass 3 (gated on the exact tip, in this landing's turn) took")
            && posted[2].contains("turn ended after 4 minutes, before its checks did"),
        "{posted:?}"
    );
    assert!(posted[3].contains("(gated on the exact tip) took"));
}

/// Each of the next gates takes the given number of seconds, and another machine tries to land
/// an edit of Ignite's own source at its start. Returns who held the lease at each try.
fn slow_gates(world: &Arc<World>, seconds: &[f64]) -> Holders {
    let held = Arc::new(Mutex::new(Vec::new()));
    for (n, &seconds) in seconds.iter().enumerate() {
        let (other, slot) = (world.clone(), held.clone());
        world.queue_hook(move || {
            slot.lock().unwrap().push(other.hub.holder("staging"));
            other.hub.other_takes("staging", || {
                other
                    .git
                    .land_other(&[(IGNITE_B, &format!("slow {n}, {seconds} s"))]);
            });
            other.clock.advance(seconds);
        });
    }
    held
}

/// A turn that is cut off holds up every other landing for nothing, so a landing whose passes
/// need longer than one goes on without the lease until the tip stands still.
#[test]
fn a_landing_whose_last_pass_took_over_four_minutes_takes_no_turn_and_says_so() {
    let world = cloud_ignite_change();
    let held = slow_gates(&world, &[241.0; 5]);

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*held.lock().unwrap(), vec![None; 5]);
    assert!(reply.text.contains("in pass 6 ("), "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 0);
    let posted = comments(&world);
    assert_eq!(posted.len(), 5, "{posted:?}");
    assert!(
        posted[2].contains(
            "without a turn, because the last pass over the same families took 241 s and a \
             turn lasts at most 240 s"
        ),
        "{posted:?}"
    );
}

/// A landing lost three passes of 17 to 18 seconds that ran no check, because each was refused a
/// turn over an earlier pass of 678 seconds.
#[test]
fn a_pass_after_one_with_nothing_to_run_is_a_turn_whatever_an_earlier_pass_took() {
    let world = cloud_ignite_change();
    slow_gates(&world, &[300.0]);
    // The second pass judges the exact-tip families. What lands during it touches none of them,
    // so the third has nothing to run, and loses the tip just before its push.
    let other = world.clone();
    world.queue_hook(move || {
        other.git.land_other(&[("engine/e.rs", "theirs")]);
        other.clock.advance(678.0);
    });
    let mut before_push = world.git.landed_before_push.lock().unwrap();
    before_push.push_back(vec![(IGNITE_B, "just before the push")]);
    drop(before_push);
    let held = slow_gates(&world, &[100.0]);

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let posted = comments(&world);
    assert!(posted[2].contains("took 678 s and a turn"), "{posted:?}");
    assert!(posted[2].contains("and ran 0 checks"), "{posted:?}");
    assert_eq!(*held.lock().unwrap(), [Some(own())]);
    assert!(reply.text.contains("in pass 4 ("), "{}", reply.text);
}

/// The first turn is cut off, and the first complete pass after it takes 5 minutes.
#[test]
fn a_landing_whose_turn_was_cut_off_takes_none_while_its_passes_are_too_long() {
    let world = cloud_ignite_change();
    let before = slow_gates(&world, &[200.0]);
    let during = world.clone();
    world.queue_hook(move || {
        assert_eq!(during.hub.holder("staging"), Some(own()));
        during.clock.advance(4.0 * 60.0);
        let activity = steps::current().expect("the landing's activity");
        assert!(activity.wait_stop_requested(Duration::from_secs(120)));
    });
    // The first of these repeats only what the turn did not finish.
    let after = slow_gates(&world, &[10.0, 300.0, 300.0, 300.0]);

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*before.lock().unwrap(), [None]);
    assert_eq!(*after.lock().unwrap(), vec![None; 4]);
    assert_eq!(world.hub.turns_taken(), 1);
    assert_eq!(world.git.pushes().len(), 1);
}

/// A pass judges a family again when a commit changed one of its inputs, but a check of it that
/// reads none of the changed files is answered by its result from the pass before.
#[test]
fn a_check_whose_inputs_did_not_change_since_the_last_pass_is_not_run_again() {
    let world = cloud_ignite_change_with(vec![
        ("rel:mine", vec![CORE]),
        ("rel:theirs", vec![IGNITE_B]),
    ]);
    others_land_during(&world, 1);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let passes = world.gate.passes.lock().unwrap().clone();
    assert_eq!(passes, [vec!["rel:mine", "rel:theirs"], vec!["rel:theirs"]]);
}

#[test]
fn a_failed_check_ends_an_exact_tip_turn_before_the_comparison_with_staging() {
    let world = cloud_ignite_change();
    let held = others_land_during(&world, 2);
    let (failing, slot) = (world.clone(), held.clone());
    world.queue_hook(move || {
        slot.lock().unwrap().push(failing.hub.holder("staging"));
        let mut checks = failing.gate.failing.lock().unwrap();
        checks.insert("bld:core".to_owned());
    });
    let (hub, slot) = (world.hub.clone(), held.clone());
    world.gate.during_recheck(move || {
        slot.lock().unwrap().push(hub.holder("staging"));
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    // The fourth is the comparison, without the lease.
    assert_eq!(*held.lock().unwrap(), [None, None, Some(own()), None]);
    assert!(world.git.pushes().is_empty());
    assert_eq!(world.hub.holder("staging"), None);
}

#[test]
fn a_conflict_ends_an_exact_tip_turn() {
    let world = cloud_ignite_change();
    let held = others_land_during(&world, 1);
    let other = world.clone();
    world.queue_hook(move || {
        other.git.land_other(&[(CORE, "theirs")]);
        let mut repo = other.git.repo.lock().unwrap();
        repo.conflicts.insert(tree_path(), vec![CORE.to_owned()]);
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert_eq!(*held.lock().unwrap(), [None]);
    // The third pass took the lease before its rebase found the conflict.
    assert_eq!(world.hub.turns_taken(), 1);
    assert_eq!(world.hub.holder("staging"), None);
    assert!(world.git.pushes().is_empty());
}

/// A second file that a ticket and another landing both edit.
const OTHER_EDIT: &str = "ignite/crates/ignite_core/src/c.rs";

/// A pass that may have to judge every family again would hold the lease too long.
#[test]
fn a_pass_that_runs_the_whole_gate_is_no_turn() {
    // In strict mode every family is checked on the exact tip.
    let mut world = Arc::try_unwrap(cloud_ignite_change()).ok().unwrap();
    world.ctx.config.land.mode = ignite_core::config::LandMode::Strict;
    let world = Arc::new(world);
    let held = others_land_during(&world, 3);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*held.lock().unwrap(), [None, None, None]);
    assert_eq!(world.hub.turns_taken(), 0);

    // Another landing makes one of the ticket's two edits, so the rebase changes what the
    // ticket changes and its last gate carries nothing over.
    let world = cloud_ignite_change();
    world
        .git
        .start(&tree_path(), &[(CORE, "mine"), (OTHER_EDIT, "same")]);
    let held = others_land_during(&world, 1);
    let other = world.clone();
    world.queue_hook(move || other.git.land_other(&[(OTHER_EDIT, "same")]));
    let (third, slot) = (world.clone(), held.clone());
    world.queue_hook(move || slot.lock().unwrap().push(third.hub.holder("staging")));

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*held.lock().unwrap(), [None, None]);
    let judged = judged(&world);
    assert_eq!(judged[2].1, ["rel", "bld", "src"], "{judged:?}");
}

/// Three cloud landings lost 6 passes in 90 minutes, because each waited for a second lost pass
/// before its turn.
#[test]
fn a_landing_whose_first_pass_fits_in_a_turn_takes_it_after_one_lost_pass() {
    let world = cloud_ignite_change();
    let held = slow_gates(&world, &[240.0, 200.0]);

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*held.lock().unwrap(), [None, Some(own())]);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 1);
}

/// Loses a pass of 240 seconds, then finds a conflict in its next rebase, which the worker
/// resolves. The next gate takes 200 seconds.
fn conflict_after_a_lost_pass() -> (Arc<World>, Holders) {
    let mut world = Arc::try_unwrap(cloud_ignite_change()).ok().unwrap();
    let db = ignite_store::local::open_in_memory().unwrap();
    Arc::get_mut(&mut world.landing).unwrap().emergency_db = Some(Arc::new(Mutex::new(db)));
    let world = Arc::new(world);
    let other = world.clone();
    world.queue_hook(move || {
        other.git.land_other(&[(CORE, "theirs")]);
        other.clock.advance(240.0);
        let mut repo = other.git.repo.lock().unwrap();
        repo.conflicts.insert(tree_path(), vec![CORE.to_owned()]);
    });
    // Outside an activity no watcher reads the tip during the gate, which would end this
    // landing with the conflict before it lost a pass and took its turn.
    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 1);
    assert_eq!(world.hub.holder("staging"), None);
    world.git.repo.lock().unwrap().conflicts.clear();
    let held = slow_gates(&world, &[200.0]);
    (world, held)
}

/// One of those landings lost a pass in each of three `ignite land` commands, because every new
/// command began counting again.
#[test]
fn a_landing_run_again_after_a_conflict_begins_with_its_turn() {
    let (world, held) = conflict_after_a_lost_pass();

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*held.lock().unwrap(), [Some(own())]);
    assert!(reply.text.contains("in pass 1 ("), "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 2);
    // The turn judged the whole change, because the conflict may have changed any of it.
    assert_eq!(judged(&world)[1].1, ["rel", "bld", "src"]);
}

#[test]
fn a_lost_pass_is_forgotten_after_an_hour_and_after_a_failed_gate() {
    let (world, held) = conflict_after_a_lost_pass();
    world.clock.advance(3700.0);
    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*held.lock().unwrap(), [None]);

    let (world, _) = conflict_after_a_lost_pass();
    let failing = |on: bool| {
        let mut checks = world.gate.failing.lock().unwrap();
        checks.clear();
        checks.extend(on.then(|| "bld:core".to_owned()));
    };
    failing(true);
    world.git.commit_on(&tree_path(), &[(CORE, "resolved")]);
    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 2);
    failing(false);
    world.git.commit_on(&tree_path(), &[(CORE, "fixed")]);
    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 2);
}

/// The landing of `t.1` that begins as number `n` becomes protected.
fn protect(hub: &LeaseHub, n: u32, commit: &Commit) {
    for _ in 0..2 {
        ask(hub, "t.1", ProtectionStep::Lost);
    }
    let landing = Timestamp::EPOCH.plus_seconds(f64::from(n));
    let commit = commit.clone();
    ask(hub, "t.1", ProtectionStep::Protect { landing, commit });
}

/// Ends the protected landing that began as number `n`.
fn unprotect(hub: &LeaseHub, n: u32) {
    let landing = Timestamp::EPOCH.plus_seconds(f64::from(n));
    ask(hub, "t.1", ProtectionStep::End { landing });
}

/// Another machine tries to land during each of the first 6 rechecks of `t.2`, and `during` runs
/// after each try with its number, from 1. Returns who held the lease at each try.
fn others_land_during_rechecks(world: &World, during: impl Fn(usize) + Send + 'static) -> Holders {
    let held = Arc::new(Mutex::new(Vec::new()));
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let slot = held.clone();
    world.gate.during_recheck(move || {
        let mut tries = slot.lock().unwrap();
        if tries.len() == 6 {
            return;
        }
        tries.push(hub.holder("staging"));
        if other_lands(&hub, &git, 100 + u32::try_from(tries.len()).unwrap()) {
            clock.advance(SHORT_S);
        }
        during(tries.len());
    });
    held
}

/// A cloud landing lost at least four passes in a row that each began as its turn. Each time a
/// protected landing conflicted with it just then, so it gave the lease back, waited, and
/// rechecked without the lease while other landings moved the tip.
#[test]
fn a_turn_given_back_for_a_protected_landing_is_taken_again_before_the_checks() {
    let mut world = blocked(true);
    unprotect(&world.hub, 0);
    let commit = head(&world, "tree-01");
    let began = Arc::new(AtomicU32::new(0));
    let (hub, latest) = (world.hub.clone(), began.clone());
    in_each_pause(&mut world, move |_| {
        assert_eq!(hub.holder("staging"), None);
        unprotect(&hub, latest.load(Ordering::SeqCst));
    });
    let held = others_land_during_rechecks(&world, |_| {});
    // `t.1` is protected as each pass's first request for a turn is granted.
    let (hub, tries, asked) = (world.hub.clone(), held.clone(), Mutex::new(0));
    world.hub.on_acquire(move |said| {
        if said["ticket"] != "t.2" || said["turn"] != true {
            return;
        }
        let pass = tries.lock().unwrap().len();
        let mut asked = asked.lock().unwrap();
        if *asked < pass {
            *asked = pass;
            protect(&hub, began.fetch_add(1, Ordering::SeqCst) + 1, &commit);
        }
    });

    let reply = world.land_as("tree-02", "local_b");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let own = Some("m-1:t.2".to_owned());
    assert_eq!(*held.lock().unwrap(), [None, own], "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 2);
}

/// `t.1` becomes protected during the checks of the turn of `t.2`, which therefore may not push,
/// and `staging` moves while `t.2` waits. Its next pass is its turn again, in the same tree.
#[test]
fn a_turn_that_a_protected_landing_ends_before_the_push_is_still_due_in_the_next_pass() {
    let mut world = blocked(true);
    unprotect(&world.hub, 0);
    let commit = head(&world, "tree-01");
    let (hub, git) = (world.hub.clone(), world.git.clone());
    in_each_pause(&mut world, move |n| {
        assert_eq!(hub.holder("staging"), None);
        match n {
            2 => assert!(other_lands(&hub, &git, n)),
            5 => unprotect(&hub, 1),
            _ => {}
        }
    });
    let hub = world.hub.clone();
    let held = others_land_during_rechecks(&world, move |recheck| {
        if recheck == 2 {
            protect(&hub, 1, &commit);
        }
    });

    let reply = world.land_as("tree-02", "local_b");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let own = Some("m-1:t.2".to_owned());
    assert_eq!(*held.lock().unwrap(), [None, own.clone(), own]);
    assert!(reply.text.contains("in pass 3 ("), "{}", reply.text);
}
