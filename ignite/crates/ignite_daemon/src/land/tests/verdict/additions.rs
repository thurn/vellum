//! `[land.merge_additions]`: a replay whose conflicts are only additions on both sides keeps
//! both, and lands only when the merged text passes lint.

use ignite_core::config::MergeAdditions;
use ignite_core::protocol::client::{Exit, Reply};

use super::{World, base_of, in_verdict_mode, store_verdict};

const MINE: &str = "A => 1, C => 3";
const LANDED: &str = "A => 1, B => 2";

/// Lands a change to `text/lead.rs` over a commit that changed it too. `additions` says whether
/// both only added lines, and `compiles` whether the merged text does.
fn land(additions: bool, compiles: bool, lint: &[&str]) -> (World, Reply) {
    let mut world = in_verdict_mode(super::super::world_with_checks(vec![(
        "unit:text",
        vec!["text/lead.rs"],
    )]));
    world.ctx.config.land.merge_additions = Some(MergeAdditions {
        paths: vec!["text/*.rs".to_owned()],
        lint: lint.iter().map(|family| (*family).to_owned()).collect(),
    });
    world.gate.builds.lock().unwrap().push("unit");
    world.hold("tree-01", "t.1", "local_a", &[("text/lead.rs", MINE)]);
    store_verdict(&world, &base_of(&world));
    world.git.land_other(&[("text/lead.rs", LANDED)]);
    {
        let mut repo = world.git.repo.lock().unwrap();
        repo.overlaps_conflict = true;
        repo.only_additions = additions;
    }
    if !compiles {
        let broken = vec![("text/lead.rs", MINE)];
        world
            .gate
            .unbuildable_with
            .lock()
            .unwrap()
            .push(("unit:text", broken));
    }
    let reply = world.land_as("tree-01", "local_a");
    (world, reply)
}

fn refused_as_a_conflict(world: &World, reply: &Reply) {
    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert!(reply.text.contains("text/lead.rs"), "{}", reply.text);
    assert!(!reply.text.contains("unit:text"), "{}", reply.text);
    assert!(world.git.pushes().is_empty());
}

#[test]
fn merged_additions_land_after_lint_passes() {
    let (world, reply) = land(true, true, &["unit"]);

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(!world.gate.checks_runs.lock().unwrap().is_empty());
    assert_eq!(world.git.pushes().len(), 1);
    assert!(
        reply
            .text
            .contains("kept both sides' added lines in text/lead.rs"),
        "{}",
        reply.text
    );
}

#[test]
fn merged_additions_that_fail_lint_are_refused_with_the_conflict() {
    let (world, reply) = land(true, false, &["unit"]);

    refused_as_a_conflict(&world, &reply);
}

#[test]
fn any_other_conflict_is_refused_before_a_check_runs() {
    let (world, reply) = land(false, true, &["unit"]);

    refused_as_a_conflict(&world, &reply);
    assert!(world.gate.checks_runs.lock().unwrap().is_empty());
}

/// A pass of one family says nothing about what the other would find.
#[test]
fn a_lint_family_with_no_check_to_run_refuses_the_merge() {
    let (world, reply) = land(true, true, &["unit", "style"]);

    refused_as_a_conflict(&world, &reply);
}
