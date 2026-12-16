//! A verdict reused after `ignite sync` rebased the branch without changing the change: the
//! gate does not run again, and the replay past the verdict's own base runs the build families.

use std::sync::atomic::Ordering;

use ignite_core::ids::TreeId;
use ignite_core::protocol::client::{Exit, Reply};

use super::{World, base_of, in_verdict_mode, world};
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
