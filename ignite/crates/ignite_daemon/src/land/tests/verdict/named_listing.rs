//! A conflict resolved after a gate that listed a family by name alone, on a machine that has no
//! other listing of it, as a cloud container has none.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use ignite_core::protocol::client::Exit;

use super::{World, in_verdict_mode, world};
use crate::land::Landing;
use crate::land::env::ChecksGate;

const MANIFEST: &str = r#"
[family.unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
inputs = ["src"]
digest_inputs = ["data/*.json"]
needs = ["program"]
list = "lister"
list_names = "lister names"
run = "runner {checks}"

[product.program]
build = "build program"
inputs = ["src"]
outputs = ["out"]
"#;
const NAMES: &str = r#"{"check":"unit:x","inputs":["data/core.json"]}"#;

/// A landing over the machine's own gate, whose tree changes an input of the family, so that
/// the gate lists it by name, and `notes.md`, which it cannot read.
fn machine() -> (World, Arc<ignite_core::fakes::FakeBuilds>) {
    let mut world = in_verdict_mode(world());
    world.hub.verdicts_unread.store(true, Ordering::SeqCst);
    let mine = [("src/a.py", "mine"), ("notes.md", "mine")];
    let (ctx, checks, _, _, builds) = crate::checks::tests::tip_test_world(
        MANIFEST,
        &["src/a.py", "notes.md"],
        NAMES,
    );
    world.ctx.launcher = ctx.launcher;
    world.ctx.builds = builds.clone();
    std::fs::create_dir_all(ctx.repo.join("src")).unwrap();
    for (path, text) in mine {
        std::fs::write(ctx.repo.join(path), text).unwrap();
    }
    world.git.start(&ctx.repo, &mine);
    let clock = world.clock.clone();
    let previous = &world.landing;
    world.landing = Arc::new(Landing {
        trees: previous.trees.clone(),
        records: crate::land::Records::new(&world.records),
        gate: Arc::new(ChecksGate { checks }),
        express: None,
        format: None,
        pause: Arc::new(move |seconds| clock.advance(seconds)),
        emergency_db: None,
    });
    world.hold("tree-01", "t.1", "local_a", &mine);
    (world, builds)
}

#[test]
fn a_family_listed_by_name_is_carried_past_a_conflict_it_cannot_read() {
    let (world, builds) = machine();
    world
        .git
        .push_refused
        .store(true, Ordering::SeqCst);
    let refused = world.land_as("tree-01", "local_a");
    assert_ne!(refused.exit, Exit::Success, "{}", refused.text);
    let built = builds.requests().len();
    assert_ne!(built, 0, "{}", refused.text);
    world
        .git
        .push_refused
        .store(false, Ordering::SeqCst);
    world
        .git
        .land_other(&[("data/core.json", "theirs"), ("notes.md", "theirs")]);
    let resolved = [("src/a.py", "mine"), ("notes.md", "both")];
    world.hold("tree-01", "t.1", "local_a", &resolved);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("carried"), "{}", reply.text);
    assert_eq!(builds.requests().len(), built, "{}", reply.text);
}
