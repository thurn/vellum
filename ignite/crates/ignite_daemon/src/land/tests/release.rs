//! When a landing judges the release family, and what it does after its push before replying.

use std::sync::{Arc, Mutex};

use ignite_core::protocol::client::Exit;

use super::fakes::CacheGate;
use super::races::{CORE, IGNITE_B, comments};
use super::{World, world_with};
use crate::land::Landing;
use crate::land::records::Records;

/// A world with a release branch whose gate runs `checks`, leaves the checks in `left` to tip
/// verification and does not list the families in `cold`.
pub(super) fn release_world(
    checks: Vec<(&'static str, Vec<&'static str>)>,
    left: Vec<&'static str>,
    cold: Vec<&'static str>,
) -> World {
    let mut world = world_with(checks.clone(), Vec::new());
    let repository = &mut world.ctx.config.repository;
    repository.release = Some("release".to_owned());
    repository.release_family = Some("rel".to_owned());
    world.gate = Arc::new(CacheGate {
        checks,
        left,
        cold,
        ..CacheGate::default()
    });
    let pause_clock = world.clock.clone();
    world.landing = Arc::new(Landing {
        trees: world.trees.clone(),
        gate: world.gate.clone(),
        records: Records::new(&world.records),
        express: None,
        format: None,
        pause: Arc::new(move |seconds| pause_clock.advance(seconds)),
        emergency_db: None,
    });
    world
}

pub(super) fn released(world: &World) -> Vec<String> {
    let repo = world.git.repo.lock().unwrap();
    repo.branch_pushes
        .iter()
        .map(|(branch, _)| branch.clone())
        .collect()
}

/// A gate that left only checks of other families to tip verification ran the whole release
/// family, so its outcomes move the release without running the family again.
#[test]
fn checks_of_other_families_left_to_tip_do_not_rerun_the_release_family() {
    let world = release_world(
        vec![
            ("unit:a", vec!["a.txt"]),
            ("unit:slow", vec!["ignite/lib.rs"]),
            ("rel:smoke", vec!["ignite/lib.rs"]),
        ],
        vec!["unit:slow"],
        Vec::new(),
    );
    world.hold("tree-01", "t.1", "local_a", &[("ignite/lib.rs", "new")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply
            .text
            .contains("tip      1 checks left to tip verification"),
        "{}",
        reply.text
    );
    assert!(world.gate.family_runs.lock().unwrap().is_empty());
    assert_eq!(released(&world), ["release"]);
}

/// A release family check the gate left to tip verification has the family run before the
/// push.
#[test]
fn a_release_check_left_to_tip_has_the_family_run_before_the_push() {
    let world = release_world(
        vec![
            ("rel:smoke", vec!["ignite/lib.rs"]),
            ("rel:slow", vec!["ignite/lib.rs"]),
        ],
        vec!["rel:slow"],
        Vec::new(),
    );
    world.hold("tree-01", "t.1", "local_a", &[("ignite/lib.rs", "new")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*world.gate.family_runs.lock().unwrap(), ["rel"]);
    assert_eq!(released(&world), ["release"]);
    // The family's run took its checks back from tip verification.
    assert!(!reply.text.contains("tip      "), "{}", reply.text);
}

/// A release family the gate did not list, because listing it needs a product the tree has
/// never built, is built and run before the push, and its run counts with the gate.
#[test]
fn an_unlisted_release_family_is_run_before_the_push() {
    let world = release_world(
        vec![
            ("unit:a", vec!["a.txt"]),
            ("rel:smoke", vec!["ignite/lib.rs"]),
        ],
        Vec::new(),
        vec!["rel"],
    );
    let pushes_at_family_run = Arc::new(Mutex::new(None));
    let slot = pushes_at_family_run.clone();
    let git = world.git.clone();
    *world.gate.on_family.lock().unwrap() = Some(Box::new(move || {
        *slot.lock().unwrap() = Some(git.pushes().len());
    }));
    world.hold("tree-01", "t.1", "local_a", &[("ignite/lib.rs", "new")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*world.gate.family_runs.lock().unwrap(), ["rel"]);
    assert_eq!(*pushes_at_family_run.lock().unwrap(), Some(0));
    assert_eq!(released(&world), ["release"]);
    assert!(
        !reply
            .text
            .contains("not listed, as listing needs a product"),
        "{}",
        reply.text
    );
    assert!(reply.text.contains("gate     2 checks"), "{}", reply.text);
}

/// Once the landing has pushed, the ticket closes and its tree is released before the release
/// branch is pushed, which is the only work left before the reply.
#[test]
fn the_ticket_tree_is_released_before_the_release_branch_is_pushed() {
    let world = release_world(
        vec![("rel:smoke", vec!["ignite/lib.rs"])],
        Vec::new(),
        Vec::new(),
    );
    let at_release_push = Arc::new(Mutex::new(None));
    let slot = at_release_push.clone();
    let trees = world.trees.clone();
    let hub = world.hub.clone();
    let gate = world.gate.clone();
    *world.git.on_branch_push.lock().unwrap() = Some(Box::new(move || {
        *slot.lock().unwrap() = Some((
            trees.released.lock().unwrap().len(),
            hub.hub.landings().len(),
            gate.passes.lock().unwrap().len(),
        ));
    }));
    world.hold("tree-01", "t.1", "local_a", &[("ignite/lib.rs", "new")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*at_release_push.lock().unwrap(), Some((1, 1, 1)));
    assert!(world.gate.family_runs.lock().unwrap().is_empty());
    assert!(
        reply.text.contains("release  release moved to"),
        "{}",
        reply.text
    );
}

/// A landing that changes only check manifests, whose directory lies under Ignite's source,
/// judges no release: no executable compiles them, so the release stays where it is and no
/// daemon builds or restarts into a new one.
#[test]
fn a_landing_that_changes_only_check_manifests_moves_no_release() {
    let mut world = release_world(
        vec![("rel:smoke", vec!["ignite/checks/rest.toml"])],
        Vec::new(),
        Vec::new(),
    );
    world.ctx.config.repository.checks = "ignite/checks".into();
    world.hold(
        "tree-01",
        "t.1",
        "local_a",
        &[("ignite/checks/rest.toml", "new")],
    );

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(world.gate.family_runs.lock().unwrap().is_empty());
    assert!(released(&world).is_empty(), "{}", reply.text);
    assert!(!reply.text.contains("release  "), "{}", reply.text);
}

/// Lands `edits` one at a time, each while the release family runs in one more pass.
fn advance_in_each_family_run(world: &Arc<World>, mut edits: Vec<(&'static str, &'static str)>) {
    if edits.is_empty() {
        return;
    }
    let edit = edits.remove(0);
    let other = world.clone();
    *world.gate.on_family.lock().unwrap() = Some(Box::new(move || {
        other.git.land_other(&[edit]);
        advance_in_each_family_run(&other, edits);
    }));
}

/// The gate leaves the release tests out, so each pass runs what the moved tip sends back of
/// the release family. Two commits move the tip in a package that `rel:batch` does not read, then
/// one edits an input it does read. It runs once for the first three tips and again for the
/// last, and the release moves to the commit pushed there.
#[test]
fn a_moved_base_runs_only_the_release_tests_whose_inputs_changed() {
    const SHARED: &str = "ignite/crates/ignite_os/src/shared.rs";
    let mut world = release_world(
        vec![
            ("rel:batch", vec![CORE, SHARED]),
            ("rel:other", vec![IGNITE_B]),
        ],
        vec!["rel:batch", "rel:other"],
        Vec::new(),
    );
    world.ctx.config.land.mode = ignite_core::config::LandMode::Verdict;
    world.ctx.machine = "cloud-cse_test".parse().unwrap();
    world
        .hub
        .hub
        .insert_ticket(super::ticket_titled("t.1", "Change Ignite"));
    world.hold("tree-01", "t.1", "local_a", &[(CORE, "mine")]);
    let world = Arc::new(world);
    advance_in_each_family_run(
        &world,
        vec![
            (IGNITE_B, "first"),
            (IGNITE_B, "second"),
            (SHARED, "edited"),
        ],
    );

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        *world.gate.family_checks_run.lock().unwrap(),
        [
            vec!["rel:batch", "rel:other"],
            vec!["rel:other"],
            vec!["rel:other"],
            vec!["rel:batch"],
        ]
    );
    let comments = comments(&world);
    let counts = [
        "It reused 0 check results and ran 2 checks.",
        "It reused 1 check results and ran 1 checks.",
        "It reused 1 check results and ran 1 checks.",
    ];
    assert_eq!(comments.len(), counts.len(), "{comments:?}");
    for (comment, count) in comments.iter().zip(counts) {
        assert!(comment.contains(count), "{comment}");
    }
    // Only the commit on the last tip was published, and the release moved to that commit.
    let pushes = world.git.pushes();
    assert_eq!(pushes.len(), 1);
    let repo = world.git.repo.lock().unwrap();
    let last_tip = repo.history[repo.history.len() - 2].clone();
    assert_eq!(
        repo.branch_pushes,
        [("release".to_owned(), pushes[0].1.clone())]
    );
    drop(repo);
    assert_eq!(world.git.parent_of(&pushes[0].1), Some(last_tip));
}

/// The gate leaves the release family for the separate run before the push.
/// A policy change affects only its reader. A subsequent change to a build
/// input breaks the other test, so neither the daemon nor the hub may publish.
#[test]
fn a_failed_release_test_after_two_tip_moves_withholds_publication() {
    const POLICY: &str = "ignite.toml";
    const BUILD: &str = "ignite/crates/ignite_os/Cargo.toml";
    let mut world = release_world(
        vec![
            ("rel:policy", vec![CORE, POLICY]),
            ("rel:consumer", vec![CORE, BUILD]),
        ],
        vec!["rel:policy", "rel:consumer"],
        Vec::new(),
    );
    world.ctx.config.land.mode = ignite_core::config::LandMode::Verdict;
    world.ctx.machine = "cloud-cse_test".parse().unwrap();
    world
        .hub
        .hub
        .insert_ticket(super::ticket_titled("t.1", "Change Ignite"));
    world.hold("tree-01", "t.1", "local_a", &[(CORE, "mine")]);
    world
        .gate
        .broken_by
        .lock()
        .unwrap()
        .push(("rel:consumer", BUILD, "new feature"));
    let world = Arc::new(world);
    advance_in_each_family_run(&world, vec![(POLICY, "changed"), (BUILD, "new feature")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        *world.gate.family_checks_run.lock().unwrap(),
        [
            vec!["rel:policy", "rel:consumer"],
            vec!["rel:policy"],
            vec!["rel:consumer"]
        ]
    );
    assert!(
        reply.text.contains("rel checks did not pass"),
        "{}",
        reply.text
    );
    assert!(released(&world).is_empty());
    assert_eq!(world.landings()[0].release, None);
}
