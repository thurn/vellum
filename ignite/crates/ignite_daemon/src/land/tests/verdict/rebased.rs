//! A verdict reused after `ignite sync` rebased the branch without changing the change: the
//! gate does not run again, and the replay past the verdict's own base runs the build families.

use std::sync::atomic::Ordering;

use ignite_core::ids::TreeId;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::traits::Clock;

use super::{World, base_of, in_verdict_mode, world, world_with_checks};
use crate::land::SyncVerb;
use crate::server::Verb;

/// A ticket that changed `a.txt`, with the build family `unit` and `recheck_builds` on, whose
/// first landing ran the gate, stored its verdict and was then refused at the push.
fn gated_then_refused() -> World {
    let mut world = in_verdict_mode(world());
    world.ctx.config.land.recheck_builds = true;
    world.gate.builds.lock().unwrap().push("unit");
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.push_refused.store(true, Ordering::SeqCst);
    let refused = world.land_as("tree-01", "local_a");
    assert_ne!(refused.exit, Exit::Success, "{}", refused.text);
    assert_eq!(
        world.gate.judged.lock().unwrap().len(),
        1,
        "{}",
        refused.text
    );
    world.git.push_refused.store(false, Ordering::SeqCst);
    world
}

fn sync(world: &World) -> Reply {
    let req = world.request("sync", "tree-01", "local_a", &[]);
    let mut ctx = world.ctx.clone();
    ctx.session.clone_from(&req.session);
    ctx.tree = Some(TreeId::new("tree-01").unwrap());
    SyncVerb {
        landing: world.landing.clone(),
    }
    .run(&ctx, &req)
}

#[test]
fn a_verdict_survives_a_rebase_over_commits_that_touch_none_of_the_change() {
    let world = gated_then_refused();
    let gated_base = base_of(&world);
    let gates = world.gate.judged.lock().unwrap().len();
    world.git.land_other(&[("b.txt", "an unrelated edit")]);
    assert_eq!(sync(&world).exit, Exit::Success);
    assert_ne!(base_of(&world), gated_base);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        world.gate.judged.lock().unwrap().len(),
        gates,
        "{}",
        reply.text
    );
    assert!(
        reply.text.contains("before the branch was rebased"),
        "{}",
        reply.text
    );
    // The change was never compiled with `b.txt`'s edit, so the build family ran on the replay.
    let runs = world.gate.checks_runs.lock().unwrap();
    assert!(
        runs.iter()
            .any(|(_, checks)| checks.iter().any(|c| c == "unit:both")),
        "{runs:?}"
    );
    assert_eq!(world.landings()[0].work.gated_base, Some(gated_base));
}

#[test]
fn a_rebase_over_a_commit_that_touches_the_change_runs_the_gate_again() {
    let world = gated_then_refused();
    let gates = world.gate.judged.lock().unwrap().len();
    world
        .git
        .land_other(&[("a.txt", "mine"), ("b.txt", "an unrelated edit")]);
    world.git.land_other(&[("a.txt", "theirs")]);
    let synced = sync(&world);
    assert_eq!(synced.exit, Exit::Success, "{}", synced.text);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        world.gate.judged.lock().unwrap().len(),
        gates + 1,
        "{}",
        reply.text
    );
    assert!(
        reply.text.contains("stored for this tree"),
        "{}",
        reply.text
    );
}

/// A ticket that changed `a.txt` and `notes.md`, whose gate passed before the push was refused.
/// `unit` and `engine` read `a.txt`, `engine` also reads `b.txt`, and `docs` reads `notes.md`.
/// Then another landing changed `landed`, and the worker rebased, which left the change as
/// `resolved`.
fn resolved_after_a_gate(landed: &[(&str, &str)], resolved: &[(&str, &str)]) -> World {
    let mut world = in_verdict_mode(world_with_checks(vec![
        ("unit:a", vec!["a.txt"]),
        ("engine:both", vec!["a.txt", "b.txt"]),
        ("docs:notes", vec!["notes.md"]),
    ]));
    world.ctx.config.land.recheck_builds = true;
    world.gate.builds.lock().unwrap().push("unit");
    let mine = [("a.txt", "mine"), ("notes.md", "mine")];
    world.hold("tree-01", "t.1", "local_a", &mine);
    world.git.push_refused.store(true, Ordering::SeqCst);
    let refused = world.land_as("tree-01", "local_a");
    assert_ne!(refused.exit, Exit::Success, "{}", refused.text);
    world.git.push_refused.store(false, Ordering::SeqCst);
    world.git.land_other(landed);
    world.hold("tree-01", "t.1", "local_a", resolved);
    world
}

/// The families each gate judged, in order.
fn judged(world: &World) -> Vec<Vec<String>> {
    let judged = world.gate.judged.lock().unwrap();
    judged
        .iter()
        .map(|(_, families)| families.clone())
        .collect()
}

#[test]
fn a_resolved_conflict_is_judged_only_by_the_families_that_read_it() {
    // `b.txt`, which `engine` reads, moved too. A replay of the passed change onto that commit
    // would not run `engine` either, because it builds nothing.
    let world = resolved_after_a_gate(
        &[("notes.md", "theirs"), ("b.txt", "theirs")],
        &[("a.txt", "mine"), ("notes.md", "both")],
    );

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(judged(&world).last().unwrap(), &["docs"], "{}", reply.text);
}

#[test]
fn a_build_family_is_judged_again_on_what_landed_since() {
    // Two changes to `a.txt` that merge by themselves can still not compile together.
    let world = resolved_after_a_gate(
        &[("notes.md", "theirs"), ("a.txt", "mine")],
        &[("a.txt", "mine"), ("notes.md", "both")],
    );

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(judged(&world).last().unwrap(), &["unit", "docs"]);
}

#[test]
fn a_change_reworked_in_a_file_every_family_reads_is_judged_whole() {
    let world = resolved_after_a_gate(
        &[("a.txt", "theirs")],
        &[("a.txt", "both"), ("notes.md", "both")],
    );

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(judged(&world).last().unwrap(), &["unit", "engine", "docs"]);
}

/// Each rebase could otherwise carry a family one base further from the one it was judged on.
#[test]
fn a_family_is_not_carried_past_the_age_limit_of_the_base_it_was_judged_on() {
    let world = resolved_after_a_gate(
        &[("notes.md", "theirs")],
        &[("a.txt", "mine"), ("notes.md", "both")],
    );
    world.git.push_refused.store(true, Ordering::SeqCst);
    world.land_as("tree-01", "local_a");
    world.git.push_refused.store(false, Ordering::SeqCst);
    assert_eq!(judged(&world).last().unwrap(), &["docs"]);
    let first = world.git.repo.lock().unwrap().history[0].clone();
    let limit = world.ctx.config.land.max_base_age_hours;
    let long_ago = world.clock.now().plus_seconds(-(limit + 1.0) * 3600.0);
    world
        .git
        .repo
        .lock()
        .unwrap()
        .committed
        .insert(first, long_ago);
    world.git.land_other(&[("notes.md", "again")]);
    let again = [("a.txt", "mine"), ("notes.md", "all")];
    world.hold("tree-01", "t.1", "local_a", &again);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(judged(&world).last().unwrap(), &["unit", "engine", "docs"]);
}
